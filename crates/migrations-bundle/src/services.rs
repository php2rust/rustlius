//! The classes of doctrine/migrations that the container makes.
//!
//! A migration is an SQL file here and not a class. The service that makes the
//! classes of migrations (`MigrationFactory`) is used for the versions that
//! have Rust code, when this code asks for its object.
//!
//! Upstream: doctrine/migrations src/DependencyFactory.php

use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use doctrine_bundle::services::registry::registry_of;
use doctrine_migrations::command::{self, CLASSES};
use doctrine_migrations::comparator::Comparator;
use doctrine_migrations::{
    Configuration, Migrations, ObjectFactory, SchemaFuture, TableConfiguration,
};
use package_bundle::service::{Service, add_class, argument, text, typed_argument};
use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Thrown, Value};
use php2rs_doctrine_dbal::Connection;
use php2rs_doctrine_orm::entity_manager_interface::{EntityManagerInterface, entity_manager_of};
use php2rs_doctrine_orm::object::construct;
use php2rs_doctrine_orm::tools::schema_tool::SchemaTool;
use php2rs_doctrine_persistence::ManagerRegistry;
use php2rs_doctrine_persistence::mapping::AbstractClassMetadataFactory as _;
use symfony_console::application::SharedCommand;
use symfony_console::command::command::Command;
use symfony_dependency_injection::class_metadata::{
    ClassMetadata, ClassRegistry, MethodMetadata, SharedGlobals, current_globals,
};
use symfony_dependency_injection::exception::{Error, ErrorKind, Result, to_thrown};
use symfony_dependency_injection::service_object::call_method;

const CONFIGURATION: &str = "Doctrine\\Migrations\\Configuration\\Configuration";
const TABLE: &str = "Doctrine\\Migrations\\Metadata\\Storage\\TableMetadataStorageConfiguration";
const EXISTING_CONFIGURATION: &str =
    "Doctrine\\Migrations\\Configuration\\Migration\\ExistingConfiguration";
const MANAGER_LOADER: &str =
    "Doctrine\\Migrations\\Configuration\\EntityManager\\ManagerRegistryEntityManager";
const CONNECTION_LOADER: &str =
    "Doctrine\\Migrations\\Configuration\\Connection\\ConnectionRegistryConnection";
const FACTORY: &str = "Doctrine\\Migrations\\DependencyFactory";
const COMPARATOR: &str = "Doctrine\\Migrations\\Version\\Comparator";
const MIGRATION_FACTORY: &str = "Doctrine\\Migrations\\Version\\MigrationFactory";
const DBAL_MIGRATION_FACTORY: &str = "Doctrine\\Migrations\\Version\\DbalMigrationFactory";

/// The value of a lock; the data of a thread that stopped is still good.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// An object whose state its setters change.
type Settings<T> = Mutex<T>;

/// The order of the versions as a service.
#[derive(Debug)]
pub struct ComparatorObject {
    class: &'static str,
    comparator: Arc<dyn Comparator>,
}

impl ComparatorObject {
    /// The object of the class `class`.
    pub fn value(class: &'static str, comparator: Arc<dyn Comparator>) -> Value {
        Value::new_object(Self { class, comparator })
    }
}

impl PhpObject for ComparatorObject {
    fn class(&self) -> &str {
        self.class
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }
}

/// From where the commands get the database.
#[derive(Clone)]
struct Loader {
    registry: Arc<dyn ManagerRegistry>,
    name: Option<String>,
}

/// `DependencyFactory`.
struct Factory {
    configuration: Value,
    loader: Loader,
    /// The source is an entity manager and not only a connection.
    has_entities: bool,
    /// `setDefinition()`: the services that replace those of the package.
    definitions: Mutex<PhpArray>,
    globals: SharedGlobals,
}

impl Factory {
    fn new(arguments: &PhpArray, has_entities: bool) -> Result<Self> {
        let loader = typed_argument(arguments, FACTORY, (1, "loader"), "Loader", |value| {
            Service::<Loader>::of(value).cloned()
        })?;
        Ok(Self {
            configuration: argument(arguments, 0, "configurationLoader"),
            loader,
            has_entities,
            definitions: Mutex::new(PhpArray::new()),
            globals: current_globals(),
        })
    }

    fn call(&self, name: &str, arguments: &[Value]) -> Option<std::result::Result<Value, Thrown>> {
        if name == "getMigrationFactory" {
            return Some(Ok(DbalMigrationFactory::value()));
        }
        if name != "setDefinition" {
            return None;
        }
        if let [id, definition] = arguments {
            lock(&self.definitions).insert(text(id).as_str(), definition.clone());
        }
        Some(Ok(Value::Null))
    }

    /// `getVersionComparator()`.
    fn comparator(&self) -> Result<Option<Arc<dyn Comparator>>> {
        let definition = lock(&self.definitions).get(&COMPARATOR.into()).cloned();
        let Some(definition) = definition else {
            return Ok(None);
        };
        let service = call_method(&definition, "__invoke", &[])?;
        let comparator = service
            .as_object()
            .and_then(|object| object.downcast_ref::<ComparatorObject>())
            .map(|object| Arc::clone(&object.comparator));
        comparator.map(Some).ok_or_else(|| {
            Error::runtime(format!(
                "The service for \"{COMPARATOR}\" is a {}, which has no Rust class.",
                service.debug_type()
            ))
        })
    }

    /// `getMigrationFactory()`: that of the application, or that of the
    /// package.
    fn objects(&self) -> ObjectFactory {
        let definition = lock(&self.definitions)
            .get(&MIGRATION_FACTORY.into())
            .cloned();
        Arc::new(move |version| {
            let version = Value::from(version);
            let Some(definition) = &definition else {
                return construct_version(&version);
            };
            let factory = call_method(definition, "__invoke", &[]);
            let factory = factory.map_err(to_thrown)?;
            let object = call_method(&factory, "createVersion", &[version]);
            object.map_err(to_thrown)
        })
    }

    /// What the commands use.
    fn migrations(&self) -> Result<Migrations> {
        let settings = Service::<Settings<Configuration>>::of(&self.configuration)
            .ok_or_else(|| Error::runtime("The migrations have no configuration."))?;
        let mut configuration = lock(settings).clone();
        if let Some(comparator) = self.comparator()? {
            configuration.comparator = comparator;
        }
        configuration.factory = Some(self.objects());
        let globals = Arc::clone(&self.globals);
        configuration.environment = Arc::new(move |name| {
            let globals = lock(&globals);
            globals.env.get(&name.into()).map(text)
        });
        let Loader { registry, name } = self.loader.clone();
        if !self.has_entities {
            let connection = registry
                .get_connection(name.as_deref())
                .map_err(|error| Error::from_thrown(&error))?;
            let connection = connection
                .downcast::<Connection>()
                .map_err(|_| Error::runtime("The registry has no connection."))?;
            return Ok(Migrations::new(
                connection,
                configuration,
                Arc::new(|| Box::pin(async { Err(no_entities()) })),
            ));
        }
        let manager = registry
            .get_manager(name.as_deref())
            .map_err(|error| Error::from_thrown(&error))?;
        let manager = entity_manager_of(manager)
            .ok_or_else(|| Error::runtime("The manager is not that of the ORM."))?;
        let connection = Arc::clone(manager.get_connection());
        let events = manager.get_event_manager();
        let schema = Arc::new(move || entity_schema(Arc::clone(&manager)));
        Ok(Migrations::new(connection, configuration, schema).with_events(events))
    }
}

impl fmt::Debug for Factory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Factory").finish_non_exhaustive()
    }
}

/// `DbalMigrationFactory`.
struct DbalMigrationFactory;

impl DbalMigrationFactory {
    /// The service.
    fn value() -> Value {
        Service::new(DBAL_MIGRATION_FACTORY, Self)
            .implementing(&[MIGRATION_FACTORY])
            .with_methods(&["createVersion"], |_, _, arguments| {
                arguments.first().map(construct_version)
            })
            .into_value()
    }
}

/// The object of a version whose class the application registered.
fn construct_version(version: &Value) -> std::result::Result<Value, Thrown> {
    construct(&text(version), &[]).map(Value::Object)
}

/// `MissingDependency::noSchemaProvider()`.
fn no_entities() -> Thrown {
    Thrown::new(
        "Doctrine\\Migrations\\Exception\\MissingDependency",
        "No schema provider is available.",
        0,
    )
}

/// `OrmSchemaProvider`: the tables of the entities, in the order of their
/// names.
fn entity_schema(manager: Arc<dyn EntityManagerInterface>) -> SchemaFuture {
    Box::pin(async move {
        let mut classes = manager.get_metadata_factory().get_all_metadata()?;
        classes.sort_by_key(|class| class.read().get_table_name().unwrap_or_default());
        let tool = SchemaTool::new(&manager);
        tool.get_schema_from_metadata_async(&classes).await
    })
}

/// Gives the class `class` the static method `name`.
fn add_static(
    classes: &mut ClassRegistry,
    class: &str,
    name: &str,
    implementation: impl Fn(&PhpArray) -> Result<Value> + Send + Sync + 'static,
) {
    let method = MethodMetadata::public(name)
        .with_static(true)
        .with_implementation(implementation);
    classes.add_implementation(ClassMetadata::class(class).with_method(method));
}

/// Gives the classes of the package their constructors.
pub(crate) fn register_classes(classes: &mut ClassRegistry) {
    add_class(classes, CONFIGURATION, &[], |_| {
        let configuration = Settings::new(Configuration::new(Vec::new()));
        Ok(Service::new(CONFIGURATION, configuration)
            .with_methods(
                &[
                    "addMigrationsDirectory",
                    "setAllOrNothing",
                    "setCheckDatabasePlatform",
                    "setMetadataStorageConfiguration",
                    "setTransactional",
                ],
                configure,
            )
            .into_value())
    });
    add_class(classes, TABLE, &[], |_| {
        let table = Settings::new(TableConfiguration::default());
        Ok(Service::new(TABLE, table)
            .with_methods(
                &[
                    "setExecutedAtColumnName",
                    "setExecutionTimeColumnName",
                    "setTableName",
                    "setVersionColumnLength",
                    "setVersionColumnName",
                ],
                configure_table,
            )
            .into_value())
    });
    add_class(classes, EXISTING_CONFIGURATION, &[], |arguments| {
        Ok(argument(arguments, 0, "configurations"))
    });
    for (class, has_entities, factory) in [
        (MANAGER_LOADER, true, "fromEntityManager"),
        (CONNECTION_LOADER, false, "fromConnection"),
    ] {
        add_static(classes, class, "withSimpleDefault", move |arguments| {
            let registry = typed_argument(
                arguments,
                class,
                (0, "registry"),
                "Doctrine\\Persistence\\ManagerRegistry",
                registry_of,
            )?;
            let name = Some(text(&argument(arguments, 1, "defaultName")));
            let name = name.filter(|name| !name.is_empty());
            Ok(Service::new(class, Loader { registry, name }).into_value())
        });
        add_static(classes, FACTORY, factory, move |arguments| {
            let factory = Factory::new(arguments, has_entities)?;
            Ok(Service::new(FACTORY, factory)
                .with_methods(&["getMigrationFactory", "setDefinition"], Factory::call)
                .into_value())
        });
    }
    for (name, _) in CLASSES {
        let class = format!("Doctrine\\Migrations\\Tools\\Console\\Command\\{name}");
        add_class(classes, &class, &[], move |arguments| make(name, arguments));
    }
}

/// The command of a class.
fn make(class: &str, arguments: &PhpArray) -> Result<Value> {
    let factory = argument(arguments, 0, "dependencyFactory");
    let factory = Service::<Factory>::of(&factory)
        .ok_or_else(|| Error::runtime("The command has no dependency factory."))?;
    let command: Command = command::of_class(class, &factory.migrations()?)
        .ok_or_else(|| Error::runtime(format!("There is no command \"{class}\".")))?
        .map_err(|error| Error::new(ErrorKind::Other(error.class().to_owned()), error.message()))?;
    Ok(SharedCommand::new(command).to_value())
}

/// The setters of `Configuration`.
fn configure(
    settings: &Settings<Configuration>,
    name: &str,
    arguments: &[Value],
) -> Option<std::result::Result<Value, Thrown>> {
    let mut configuration = lock(settings);
    match (name, arguments) {
        ("addMigrationsDirectory", [namespace, path]) => {
            configuration.folders.push((text(namespace), text(path)));
        }
        ("setAllOrNothing", [value]) => configuration.all_or_nothing = value.is_truthy(),
        ("setMetadataStorageConfiguration", [table]) => {
            if let Some(table) = Service::<Settings<TableConfiguration>>::of(table) {
                configuration.table = lock(table).clone();
            }
        }
        // Only PHP classes need the first: an SQL file has its platform. The
        // second is the setting for new classes.
        ("setCheckDatabasePlatform" | "setTransactional", _) => {}
        _ => return None,
    }
    Some(Ok(Value::Null))
}

/// The setters of `TableMetadataStorageConfiguration`.
fn configure_table(
    settings: &Settings<TableConfiguration>,
    name: &str,
    arguments: &[Value],
) -> Option<std::result::Result<Value, Thrown>> {
    let [value] = arguments else {
        return None;
    };
    let mut table = lock(settings);
    let value = text(value);
    match name {
        "setTableName" => table.name = value,
        "setVersionColumnName" => table.version = value,
        "setVersionColumnLength" => {
            table.version_length = value.parse().unwrap_or(table.version_length);
        }
        "setExecutedAtColumnName" => table.executed_at = value,
        "setExecutionTimeColumnName" => table.execution_time = value,
        _ => return None,
    }
    Some(Ok(Value::Null))
}
