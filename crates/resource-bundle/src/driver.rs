//! The `doctrine/orm` driver: the parameters and services of one
//! resource (controller, manager, repository, factory). It is the only
//! driver with a port of its library, Doctrine ORM.
//!
//! Upstream: sylius/resource-bundle src/Bundle/DependencyInjection/Driver/AbstractDriver.php,
//! src/Bundle/DependencyInjection/Driver/Doctrine/AbstractDoctrineDriver.php,
//! src/Bundle/DependencyInjection/Driver/Doctrine/DoctrineORMDriver.php,
//! src/Bundle/DependencyInjection/Driver/DriverProvider.php

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use symfony_dependency_injection::alias::Alias;
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::container_interface::InvalidBehavior;
use symfony_dependency_injection::definition::Definition;
use symfony_dependency_injection::exception::{Error, Result};
use symfony_dependency_injection::reference::Reference;

use crate::metadata::Metadata;

/// `SyliusResourceBundle::DRIVER_DOCTRINE_ORM`.
pub const DOCTRINE_ORM: &str = "doctrine/orm";

/// `DoctrineORMDriver::GENERIC_ENTITIES_PARAMETER`.
pub const GENERIC_ENTITIES: &str = "sylius.doctrine.orm.container_repository_factory.entities";

const ENTITY_REPOSITORY: &str = "Sylius\\Bundle\\ResourceBundle\\Doctrine\\ORM\\EntityRepository";
const SERVICE_ENTITY_REPOSITORY: &str =
    "Doctrine\\Bundle\\DoctrineBundle\\Repository\\ServiceEntityRepository";
const REPOSITORY_INTERFACE: &str = "Sylius\\Component\\Resource\\Repository\\RepositoryInterface";
const FACTORY: &str = "Sylius\\Resource\\Factory\\Factory";
const FACTORY_INTERFACE: &str = "Sylius\\Component\\Resource\\Factory\\FactoryInterface";
const TRANSLATABLE_FACTORY: &str = "Sylius\\Resource\\Factory\\TranslatableFactoryInterface";
const OLD_TRANSLATABLE_FACTORY: &str =
    "Sylius\\Component\\Resource\\Factory\\TranslatableFactoryInterface";
/// The types of a manager argument, in the order of the aliases.
const MANAGER_TYPES: [&str; 3] = [
    "Doctrine\\Common\\Persistence\\ObjectManager",
    "Doctrine\\Persistence\\ObjectManager",
    "Doctrine\\ORM\\EntityManagerInterface",
];
/// The services of a resource controller between the factory and the
/// state machine; `None` is the manager of the resource.
const CONTROLLER_SERVICES: [Option<&str>; 10] = [
    Some("sylius.resource_controller.new_resource_factory"),
    None,
    Some("sylius.resource_controller.single_resource_provider"),
    Some("sylius.resource_controller.resources_collection_provider"),
    Some("sylius.resource_controller.form_factory"),
    Some("sylius.resource_controller.redirect_handler"),
    Some("sylius.resource_controller.flash_helper"),
    Some("sylius.resource_controller.authorization_checker"),
    Some("sylius.resource_controller.event_dispatcher"),
    // The state machine is added after these.
    Some("sylius.resource_controller.resource_update_handler"),
];

/// `DriverProvider::get($metadata)->load($container, $metadata)`.
pub fn load(container: &mut ContainerBuilder, metadata: &Metadata) -> Result<()> {
    match metadata.driver().as_deref() {
        Some(DOCTRINE_ORM) => {}
        Some(other) => {
            return Err(Error::invalid_argument(format!(
                "Unknown driver \"{other}\"."
            )));
        }
        None => {
            return Err(Error::invalid_argument(format!(
                "No driver was configured on the resource \"{}\".",
                metadata.alias()
            )));
        }
    }

    for class in ["model", "controller", "factory", "repository", "form"] {
        if let Some(name) = metadata.class(class) {
            container.set_parameter(&format!("{}.class", metadata.service_id(class)), name)?;
        }
    }
    if let Some(class) = metadata.class("controller") {
        add_controller(container, metadata, &class)?;
    }
    add_manager(container, metadata)?;
    add_repository(container, metadata)?;
    if let Some(class) = metadata.class("factory") {
        add_factory(container, metadata, &class)?;
    }
    Ok(())
}

/// `new Reference($id)`.
fn reference(id: impl Into<String>) -> Value {
    Value::from(Reference::new(id))
}

/// `new Reference($id, NULL_ON_INVALID_REFERENCE)`.
fn optional(id: impl Into<String>) -> Value {
    Value::from(Reference::with_behavior(id, InvalidBehavior::Null))
}

/// `getMetadataDefinition($metadata)`.
fn metadata_definition(metadata: &Metadata) -> Definition {
    let definition = Definition::with_class("Sylius\\Resource\\Metadata\\Metadata");
    definition
        .set_factory(php_array![reference("sylius.resource_registry"), "get"])
        .set_arguments(php_array![metadata.alias()]);
    definition
}

fn add_controller(
    container: &mut ContainerBuilder,
    metadata: &Metadata,
    class: &str,
) -> Result<()> {
    let mut arguments = vec![
        Value::from(metadata_definition(metadata)),
        reference("sylius.resource_controller.request_configuration_factory"),
        optional("sylius.resource_controller.view_handler"),
        reference(metadata.service_id("repository")),
        reference(metadata.service_id("factory")),
    ];
    for service in CONTROLLER_SERVICES {
        if service == Some("sylius.resource_controller.resource_update_handler") {
            arguments.push(optional(metadata.service_id("controller_state_machine")));
        }
        arguments
            .push(service.map_or_else(|| reference(metadata.service_id("manager")), reference));
    }
    arguments.push(reference(
        "sylius.resource_controller.resource_delete_handler",
    ));

    let definition = Definition::with_class(class);
    definition
        .set_public(true)
        .set_arguments(PhpArray::list(arguments))
        .add_method_call(
            "setContainer",
            PhpArray::list([reference("service_container")]),
            false,
        )?
        .add_tag("controller.service_arguments", PhpArray::new());
    container.set_definition(&metadata.service_id("controller"), definition)?;
    Ok(())
}

/// `getManagerServiceId($metadata)`.
fn manager_id(metadata: &Metadata) -> String {
    let manager = metadata
        .parameter("options")
        .map(|options| config::at(options, "object_manager"))
        .filter(|manager| manager.is_truthy());
    manager.map_or_else(
        || "doctrine.orm.entity_manager".to_owned(),
        |name| format!("doctrine.orm.{}_entity_manager", config::string(name)),
    )
}

fn add_manager(container: &mut ContainerBuilder, metadata: &Metadata) -> Result<()> {
    let id = metadata.service_id("manager");
    container.set_alias(&id, Alias::new(manager_id(metadata), true))?;
    add_argument_aliases(container, &id, MANAGER_TYPES, metadata, "manager")
}

/// The classes and interfaces that an argument for `class` can have:
/// `array_merge(class_implements($class), [$class, $interface],
/// class_parents($class))`.
fn argument_types(container: &ContainerBuilder, class: &str, interface: &str) -> Vec<String> {
    let classes = container.class_registry();
    let Some(metadata) = classes.class(class) else {
        return vec![class.to_owned(), interface.to_owned()];
    };
    let mut types = classes.interface_names(&metadata);
    types.extend([class.to_owned(), interface.to_owned()]);
    let mut parent = metadata.parent.clone();
    while let Some(metadata) = parent.as_deref().and_then(|name| classes.class(name)) {
        types.push(metadata.name.clone());
        parent.clone_from(&metadata.parent);
    }
    types
}

/// `registerAliasForArgument()` for each type, with the name of the
/// resource and `suffix`.
fn add_argument_aliases(
    container: &mut ContainerBuilder,
    id: &str,
    types: impl IntoIterator<Item = impl AsRef<str>>,
    metadata: &Metadata,
    suffix: &str,
) -> Result<()> {
    let name = format!("{} {suffix}", metadata.humanized_name());
    for type_ in types {
        container.register_alias_for_argument(id, type_.as_ref(), Some(&name), None)?;
    }
    Ok(())
}

fn add_repository(container: &mut ContainerBuilder, metadata: &Metadata) -> Result<()> {
    let id = metadata.service_id("repository");
    let parameter = format!("{id}.class");
    let mut class = ENTITY_REPOSITORY.to_owned();
    if container.has_parameter(&parameter) {
        class = config::string(&container.get_parameter(&parameter)?);
    }
    if let Some(configured) = metadata.class("repository") {
        class = configured;
    }
    let mut generic = if container.has_parameter(GENERIC_ENTITIES) {
        let entities = container.get_parameter(GENERIC_ENTITIES)?;
        entities.as_array().cloned().unwrap_or_default()
    } else {
        PhpArray::new()
    };

    let model = metadata.class("model").unwrap_or_default();
    let manager = reference(metadata.service_id("manager"));
    let definition = Definition::with_class(&class);
    definition
        .set_public(true)
        .add_tag("sylius.repository", PhpArray::new());
    if class == ENTITY_REPOSITORY {
        definition
            .set_factory(php_array![manager, "getRepository"])
            .set_arguments(php_array![model.as_str()]);
        container.set_definition(&id, definition)?;
        // A list always has a next index.
        let _ = generic.push(Value::from(model));
    } else {
        if container
            .class_registry()
            .is_a(&class, SERVICE_ENTITY_REPOSITORY)
        {
            definition.set_arguments(php_array![reference("doctrine")]);
        } else {
            let class_metadata = Definition::with_class("Doctrine\\ORM\\Mapping\\ClassMetadata");
            class_metadata
                .set_factory(php_array![
                    reference(manager_id(metadata)),
                    "getClassMetadata"
                ])
                .set_arguments(php_array![model])
                .set_public(false);
            definition.set_arguments(php_array![manager, Value::from(class_metadata)]);
        }
        container.set_definition(&id, definition)?;

        let by_class = Definition::with_class(&class);
        by_class
            .add_tag("doctrine.repository_service", PhpArray::new())
            .set_factory(php_array![reference("service_container"), "get"])
            .set_arguments(php_array![id.as_str()]);
        container.set_definition(&class, by_class)?;
    }

    let types = argument_types(container, &class, REPOSITORY_INTERFACE);
    add_argument_aliases(container, &id, types, metadata, "repository")?;
    container.set_parameter(GENERIC_ENTITIES, generic)
}

fn add_factory(container: &mut ContainerBuilder, metadata: &Metadata, class: &str) -> Result<()> {
    let id = metadata.service_id("factory");
    let mut arguments = php_array![metadata.class("model").unwrap_or_default()];
    let translatable = container.class_registry().is_a(class, TRANSLATABLE_FACTORY);
    if translatable {
        let decorated = Definition::new(Some(FACTORY), arguments);
        arguments = php_array![
            Value::from(decorated),
            reference("sylius.translation_locale_provider"),
        ];
    }
    let definition = Definition::new(Some(class), arguments);
    definition
        .set_public(true)
        .add_tag("sylius.resource_factory", PhpArray::new());
    container.set_definition(&id, definition)?;

    let mut types = argument_types(container, class, FACTORY_INTERFACE);
    if translatable {
        types.push(OLD_TRANSLATABLE_FACTORY.to_owned());
    }
    add_argument_aliases(container, &id, types, metadata, "factory")
}
