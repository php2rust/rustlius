//! The extension `sylius_resource`, and the base of the extensions of the
//! bundles with resources.
//!
//! Upstream: sylius/resource-bundle src/Bundle/DependencyInjection/SyliusResourceExtension.php,
//! src/Bundle/DependencyInjection/Extension/AbstractResourceExtension.php

use std::sync::Arc;

use package_bundle::Services;
use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use symfony_dependency_injection::bundle_support::{attribute_argument, config};
use symfony_dependency_injection::class_metadata::{AttributeMetadata, Reflector};
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::definition::Definition;
use symfony_dependency_injection::exception::{Error, Result};

use crate::driver::{self, DOCTRINE_ORM};
use crate::metadata::Metadata;

const TRANSLITERATOR: &str = "Behat\\Transliterator\\Transliterator";
const ENTITY_MANAGER: &str = "Doctrine\\ORM\\EntityManagerInterface";
/// The tag of each service with an interface of the package.
const TAGS: [(&str, &str); 6] = [
    (
        "Sylius\\Resource\\State\\ProviderInterface",
        "sylius.state_provider",
    ),
    (
        "Sylius\\Resource\\State\\ProcessorInterface",
        "sylius.state_processor",
    ),
    (
        "Sylius\\Resource\\State\\ResponderInterface",
        "sylius.state_responder",
    ),
    (
        "Sylius\\Resource\\Factory\\FactoryInterface",
        "sylius.resource_factory",
    ),
    (
        "Sylius\\Component\\Resource\\Factory\\FactoryInterface",
        "sylius.resource_factory",
    ),
    (
        "Sylius\\Resource\\Twig\\Context\\Factory\\ContextFactoryInterface",
        "sylius.twig_context_factory",
    ),
];
/// The classes whose files the container follows.
const FOLLOWED: [&str; 6] = [
    "Sylius\\Bundle\\ResourceBundle\\DependencyInjection\\Configuration",
    "Sylius\\Resource\\Metadata\\Metadata",
    "Sylius\\Bundle\\ResourceBundle\\DependencyInjection\\Driver\\DriverProvider",
    "Sylius\\Bundle\\ResourceBundle\\DependencyInjection\\Driver\\Doctrine\\DoctrineORMDriver",
    "Sylius\\Bundle\\ResourceBundle\\DependencyInjection\\Driver\\Doctrine\\DoctrineODMDriver",
    "Sylius\\Bundle\\ResourceBundle\\DependencyInjection\\Driver\\Doctrine\\DoctrinePHPCRDriver",
];

/// `SyliusResourceExtension::load()`.
pub fn load(config: &PhpArray, services: &Services<'_>) -> Result<()> {
    services.load("services")?;
    let bundles = services.container().get_parameter("kernel.bundles")?;
    if bundles
        .as_array()
        .is_some_and(|bundles| bundles.contains_key(&"SyliusGridBundle".into()))
    {
        services.load("services/integrations/grid")?;
    }
    let translation = config::array(config, "translation");
    if config::truthy(&translation, "enabled") {
        services.load("services/integrations/translation")?;
        services
            .container()
            .set_alias(
                "sylius.translation_locale_provider",
                config::string(config::get(&translation, "locale_provider")).as_str(),
            )?
            .set_public(true);
    }
    set_parameters(config, &mut services.container())?;

    let resources = config::array(config, "resources");
    load_persistence(&config::array(config, "drivers"), &resources, services)?;
    load_resources(&resources, &mut services.container())?;
    autoconfigure(&mut services.container())
}

/// `SyliusResourceExtension::prepend()`.
pub fn prepend(container: &mut ContainerBuilder) {
    let enabled = php_array!["enabled" => true];
    container.prepend_extension_config("fos_rest", php_array!["body_listener" => enabled]);
}

fn set_parameters(config: &PhpArray, container: &mut ContainerBuilder) -> Result<()> {
    container.set_parameter(
        "sylius.resource.mapping",
        config::get(config, "mapping").clone(),
    )?;
    container.set_parameter(
        "sylius.resource.settings",
        config::get(config, "settings").clone(),
    )?;
    let has_transliterator = container.class_registry().class(TRANSLITERATOR).is_some();
    let bc_layer = if config::isset(config, "routing_path_bc_layer") {
        config::truthy(config, "routing_path_bc_layer")
    } else {
        has_transliterator
    };
    if bc_layer && !has_transliterator {
        return Err(Error::runtime(
            "The routing path bc-layer is enabled but behat/transliterator package is not installed.",
        ));
    }
    container.set_parameter("sylius.routing_path_bc_layer", bc_layer)?;
    for (alias, option) in [
        (
            "sylius.resource_controller.authorization_checker",
            "authorization_checker",
        ),
        (
            "sylius.path_segment_name_generator",
            "path_segment_name_generator",
        ),
    ] {
        container.set_alias(alias, config::string(config::get(config, option)).as_str())?;
    }

    // A program has no PHP files with metadata or with resource classes.
    let mapping = config::array(config, "mapping");
    for option in ["imports", "paths"] {
        if let Some(path) = config::array(&mapping, option).values().next() {
            return Err(Error::runtime(format!(
                "The option \"sylius_resource.mapping.{option}\" (\"{}\") is not supported.",
                config::string(path)
            )));
        }
    }
    container
        .get_definition("sylius.metadata.resource_extractor.php_file")?
        .replace_argument(0, PhpArray::new())?;
    Ok(())
}

/// `loadPersistence()`: Doctrine ORM is the only driver that can be there.
fn load_persistence(
    drivers: &PhpArray,
    resources: &PhpArray,
    services: &Services<'_>,
) -> Result<()> {
    let is_available = services.container().will_be_available(
        DOCTRINE_ORM,
        ENTITY_MANAGER,
        &["doctrine/doctrine-bundle"],
    );
    for driver in drivers.values().map(config::string) {
        if !is_available || driver != DOCTRINE_ORM {
            return Err(Error::invalid_argument(format!(
                "Driver \"{driver}\" is configured, but this driver is not available. Try running \"composer require {driver}\""
            )));
        }
    }
    for (name, resource) in resources {
        let driver = config::at(resource, "driver");
        if matches!(driver, Value::Null | Value::Bool(false)) {
            continue;
        }
        let driver = config::string(driver);
        if !is_available || driver != DOCTRINE_ORM {
            return Err(Error::invalid_argument(format!(
                "Resource \"{}\" uses drivers \"{driver}\", but this driver is not available. Try running \"composer require {driver}\"",
                config::key(name)
            )));
        }
    }
    if is_available {
        services.load("services/integrations/doctrine")?;
        services.load("services/integrations/doctrine/orm")?;
    }
    Ok(())
}

/// The parameter `sylius.resources`.
fn known_resources(container: &ContainerBuilder) -> Result<PhpArray> {
    if !container.has_parameter("sylius.resources") {
        return Ok(PhpArray::new());
    }
    let resources = container.get_parameter("sylius.resources")?;
    Ok(resources.as_array().cloned().unwrap_or_default())
}

/// Adds `resource` to `sylius.resources` and loads its driver.
fn add_resource(container: &mut ContainerBuilder, alias: &str, resource: &PhpArray) -> Result<()> {
    let mut resources = known_resources(container)?;
    resources.insert(alias, resource.clone().into());
    container.set_parameter("sylius.resources", resources)?;
    let metadata = Metadata::from_alias_and_configuration(alias, resource.clone())?;
    if config::isset(resource, "driver") && metadata.driver().is_none() {
        return Ok(());
    }
    driver::load(container, &metadata)
}

/// Adds `resource` and the resource of its translation.
fn add_resource_and_translation(
    container: &mut ContainerBuilder,
    alias: &str,
    resource: &PhpArray,
) -> Result<()> {
    add_resource(container, alias, resource)?;
    let Some(translation) = resource.get(&"translation".into()) else {
        return Ok(());
    };
    let driver = php_array!["driver" => config::get(resource, "driver").clone()];
    let translation = translation.as_array().cloned().unwrap_or_default();
    add_resource(
        container,
        &format!("{alias}_translation"),
        &config::merge(&driver, &translation),
    )
}

fn load_resources(resources: &PhpArray, container: &mut ContainerBuilder) -> Result<()> {
    for (alias, resource) in resources {
        let resource = resource.as_array().cloned().unwrap_or_default();
        add_resource_and_translation(container, &config::key(alias), &resource)?;
    }
    Ok(())
}

/// `AbstractResourceExtension::registerResources()` of the extension
/// `extension`: the resources of its configuration.
pub fn register_resources(
    extension: &str,
    application: &str,
    config: &PhpArray,
    resources: &PhpArray,
    container: &mut ContainerBuilder,
) -> Result<()> {
    let driver = config::get(config, "driver");
    container.set_parameter(
        &format!("{extension}.driver.{}", config::string(driver)),
        true,
    )?;
    container.set_parameter(&format!("{extension}.driver"), driver.clone())?;
    let driver = php_array!["driver" => driver.clone()];
    for (name, resource) in resources {
        let resource = resource.as_array().cloned().unwrap_or_default();
        add_resource_and_translation(
            container,
            &format!("{application}.{}", config::key(name)),
            &config::merge(&driver, &resource),
        )?;
    }
    Ok(())
}

/// The tag `tag` for a service with the attribute `class`, which must
/// implement `interface`.
fn tag_mutator(
    container: &mut ContainerBuilder,
    class: &str,
    interface: &'static str,
    (kind, tag, value): (&'static str, &'static str, &'static str),
) {
    let classes = container.class_registry();
    container.register_attribute_for_autoconfiguration(
        class,
        Arc::new(
            move |definition: &Definition, attribute: &AttributeMetadata, reflector: &Reflector| {
                if let Reflector::Class(class) = reflector
                    && !classes.is_a(&class.name, interface)
                {
                    return Err(Error::runtime(format!(
                        "{kind} mutator \"{}\" should implement {interface}",
                        class.name
                    )));
                }
                let given = attribute_argument(&attribute.arguments, 0, value)
                    .cloned()
                    .unwrap_or(Value::Null);
                definition.add_tag(tag, php_array![value => given]);
                Ok(())
            },
        ),
    );
}

fn autoconfigure(container: &mut ContainerBuilder) -> Result<()> {
    container.register_attribute_for_autoconfiguration(
        "Sylius\\Resource\\Metadata\\AsResource",
        Arc::new(
            |definition: &Definition, _: &AttributeMetadata, _: &Reflector| {
                definition.add_tag(
                    "container.excluded",
                    php_array!["source" => "by #[AsResource] attribute"],
                );
                Ok(())
            },
        ),
    );
    tag_mutator(
        container,
        "Sylius\\Resource\\Metadata\\AsResourceMutator",
        "Sylius\\Resource\\Metadata\\ResourceMutatorInterface",
        ("Resource", "sylius.resource_mutator", "resourceClass"),
    );
    tag_mutator(
        container,
        "Sylius\\Resource\\Metadata\\AsOperationMutator",
        "Sylius\\Resource\\Metadata\\OperationMutatorInterface",
        ("Operation", "sylius.operation_mutator", "operationName"),
    );
    for (interface, tag) in TAGS {
        container
            .register_for_autoconfiguration(interface)
            .add_tag(tag, PhpArray::new());
    }
    for class in FOLLOWED {
        container.add_object_resource(class)?;
    }
    Ok(())
}
