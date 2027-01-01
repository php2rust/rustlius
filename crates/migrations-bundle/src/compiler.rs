//! The compiler passes of the bundle.
//!
//! Upstream: doctrine/doctrine-migrations-bundle
//! DependencyInjection/CompilerPass/

use package_bundle::pass::Process;
use package_bundle::registry::reference;
use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use symfony_dependency_injection::argument::{
    BoundArgument, SERVICE_BINDING, ServiceLocatorArgument,
};
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::container_interface::InvalidBehavior;
use symfony_dependency_injection::exception::{Error, Result};
use symfony_dependency_injection::reference::Reference;

/// The passes in their order.
pub const PASSES: [(&str, Process); 2] = [
    (
        "Doctrine\\Bundle\\MigrationsBundle\\DependencyInjection\\CompilerPass\\ConfigureDependencyFactoryPass",
        configure_factory,
    ),
    (
        "Doctrine\\Bundle\\MigrationsBundle\\DependencyInjection\\CompilerPass\\RegisterMigrationsPass",
        register_migrations,
    ),
];

/// Where the migrations get their database from.
#[derive(Clone, Copy, Debug)]
struct Source {
    method: &'static str,
    loader: &'static str,
}

const CONNECTION: Source = Source {
    method: "fromConnection",
    loader: "doctrine.migrations.connection_registry_loader",
};

const ENTITY_MANAGER: Source = Source {
    method: "fromEntityManager",
    loader: "doctrine.migrations.entity_manager_registry_loader",
};

impl Source {
    /// The factory uses this source, with the one that is called `name`.
    fn choose(self, container: &ContainerBuilder, name: Option<Value>) -> Result<()> {
        if let Some(name) = name {
            container.get_definition(self.loader)?.set_argument(1, name);
        }
        container
            .get_definition("doctrine.migrations.dependency_factory")?
            .set_factory(php_array![
                "Doctrine\\Migrations\\DependencyFactory",
                self.method
            ])
            .set_argument(1, reference(self.loader));
        Ok(())
    }
}

/// The parameter `name` when it is an array.
fn names(container: &ContainerBuilder, name: &str) -> Result<PhpArray> {
    if !container.has_parameter(name) {
        return Ok(PhpArray::new());
    }
    let value = container.get_parameter(name)?;
    Ok(value.as_array().cloned().unwrap_or_default())
}

/// An error when `name` is not one of `names`.
fn check(kind: &str, name: &Value, names: &PhpArray) -> Result<()> {
    let name = config::string(name);
    if config::isset(names, &name) {
        return Ok(());
    }
    let names: Vec<_> = names.keys().map(config::key).collect();
    Err(Error::invalid_argument(format!(
        "The \"{name}\" {kind} is not defined. Did you mean one of the following: {}",
        names.join(", ")
    )))
}

/// `ConfigureDependencyFactoryPass`.
fn configure_factory(container: &mut ContainerBuilder) -> Result<()> {
    if !container.has("doctrine") {
        return Err(Error::runtime(
            "DoctrineMigrationsBundle requires DoctrineBundle to be enabled.",
        ));
    }
    let connection = container.get_parameter("doctrine.migrations.preferred_connection")?;
    if !connection.is_null() {
        let connections = names(container, "doctrine.connections")?;
        check("connection", &connection, &connections)?;
        return CONNECTION.choose(container, Some(connection));
    }
    let managers = names(container, "doctrine.entity_managers")?;
    let manager = container.get_parameter("doctrine.migrations.preferred_em")?;
    if !manager.is_null() {
        if managers.is_empty() {
            return Err(Error::invalid_argument(format!(
                "The \"{}\" entity manager is not defined. It seems that you do not have configured any entity manager in the DoctrineBundle.",
                config::string(&manager)
            )));
        }
        check("entity manager", &manager, &managers)?;
        return ENTITY_MANAGER.choose(container, Some(manager));
    }
    if managers.is_empty() {
        CONNECTION.choose(container, None)
    } else {
        ENTITY_MANAGER.choose(container, None)
    }
}

/// `RegisterMigrationsPass`.
fn register_migrations(container: &mut ContainerBuilder) -> Result<()> {
    const REPOSITORY: &str = "doctrine.migrations.service_migrations_repository";
    if !container.has_definition(REPOSITORY) {
        return Ok(());
    }
    let bind =
        |id: &str| BoundArgument::new(reference(id), false, SERVICE_BINDING, None).to_value();
    let bindings = php_array![
        "Doctrine\\DBAL\\Connection" => bind("doctrine.migrations.connection"),
        "Psr\\Log\\LoggerInterface" => bind("doctrine.migrations.logger"),
    ];
    let mut migrations = PhpArray::new();
    let services = container.find_tagged_service_ids("doctrine_migrations.migration", true)?;
    for (id, _) in services.iter() {
        let definition = container.get_definition(id)?;
        definition.set_bindings(&bindings);
        let class = definition.class().unwrap_or_default();
        migrations.insert(
            id,
            Value::from(Reference::typed(
                id,
                class,
                InvalidBehavior::Exception,
                None,
                PhpArray::new(),
            )),
        );
    }
    container
        .get_definition(REPOSITORY)?
        .replace_argument(0, ServiceLocatorArgument::new(migrations).to_value())?;
    Ok(())
}
