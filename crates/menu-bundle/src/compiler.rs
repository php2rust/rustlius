//! The compiler passes of the bundle.
//!
//! Upstream: knplabs/knp-menu-bundle DependencyInjection/Compiler/

use package_bundle::pass::Process;
use package_bundle::registry::{reference, tagged};
use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use symfony_dependency_injection::argument::ServiceClosureArgument;
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::exception::{Error, Result};

/// The passes in their order.
pub const PASSES: [(&str, Process); 3] = [
    (
        "Knp\\Bundle\\MenuBundle\\DependencyInjection\\Compiler\\RegisterMenusPass",
        register_menus,
    ),
    (
        "Knp\\Bundle\\MenuBundle\\DependencyInjection\\Compiler\\AddExtensionsPass",
        add_extensions,
    ),
    (
        "Knp\\Bundle\\MenuBundle\\DependencyInjection\\Compiler\\AddProvidersPass",
        add_providers,
    ),
];

/// `RegisterMenusPass`.
fn register_menus(container: &mut ContainerBuilder) -> Result<()> {
    const PROVIDER: &str = "knp_menu.menu_provider.lazy";
    if !container.has_definition(PROVIDER) {
        return Ok(());
    }
    let mut menus = PhpArray::new();
    for (tag, needs_method) in [("knp_menu.menu_builder", true), ("knp_menu.menu", false)] {
        container.find_tagged_service_ids(tag, true)?;
        for (id, attributes) in tagged(container, tag)? {
            let value = |name: &str| {
                if config::truthy(&attributes, name) {
                    Ok(config::string(config::get(&attributes, name)))
                } else {
                    Err(Error::invalid_argument(format!(
                        "The {name} is not defined in the \"{tag}\" tag for the service \"{id}\""
                    )))
                }
            };
            let alias = value("alias")?;
            let service = ServiceClosureArgument::new(reference(id.clone())).to_value();
            let menu = if needs_method {
                Value::from(php_array![service, value("method")?])
            } else {
                service
            };
            menus.insert(alias.as_str(), menu);
        }
    }
    container
        .get_definition(PROVIDER)?
        .replace_argument(0, menus)?;
    Ok(())
}

/// `AddExtensionsPass`.
fn add_extensions(container: &mut ContainerBuilder) -> Result<()> {
    const FACTORY: &str = "knp_menu.factory";
    if !container.has(FACTORY) {
        return Ok(());
    }
    let extensions = tagged(container, "knp_menu.factory_extension")?;
    if extensions.is_empty() {
        return Ok(());
    }
    let factory = container.find_definition(FACTORY)?;
    let class = factory.class().unwrap_or_default();
    let resolved = container
        .get_parameter_bag()
        .resolve_value(&Value::from(class.clone()), &[])?;
    let classes = container.class_registry();
    let has_method = classes
        .class(&config::string(&resolved))
        .is_some_and(|class| classes.find_method(&class, "addExtension").is_some());
    if !has_method {
        return Err(Error::invalid_argument(format!(
            "To use factory extensions, the service of class \"{class}\" registered as knp_menu.factory must implement the \"addExtension\" method"
        )));
    }
    for (id, attributes) in extensions {
        let priority = if config::isset(&attributes, "priority") {
            config::get(&attributes, "priority").clone()
        } else {
            Value::from(0)
        };
        factory.add_method_call("addExtension", php_array![reference(id), priority], false)?;
    }
    Ok(())
}

/// `AddProvidersPass`.
fn add_providers(container: &mut ContainerBuilder) -> Result<()> {
    let providers = container.find_tagged_service_ids("knp_menu.provider", false)?;
    let mut ids = providers.iter().map(|(id, _)| id);
    let provider = match (ids.next(), ids.next()) {
        (Some(id), None) => id,
        _ => "knp_menu.menu_provider.chain",
    };
    container.set_alias("knp_menu.menu_provider", provider)?;
    Ok(())
}
