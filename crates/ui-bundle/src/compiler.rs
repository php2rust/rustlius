//! The passes of the bundle.
//!
//! Upstream: sylius/ui-bundle DependencyInjection/Compiler

use package_bundle::registry::{reference, require, tagged};
use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::definition::Definition;
use symfony_dependency_injection::exception::Result;

const ICON_FINDERS: [&str; 2] = [".ux_icons.template_icon_finder", ".ux_icons.icon_finder"];
const LOADER: &str = "twig.loader.native_filesystem";
const ENVIRONMENT: &str = "sylius_ui.ux_icons.twig_environment";

/// `UrlGeneratorInterface::ABSOLUTE_PATH`.
const ABSOLUTE_PATH: i64 = 1;

/// The first of `options` with `name`, or `default`.
fn option(options: &[&PhpArray], name: &str, default: impl Into<Value>) -> Value {
    options
        .iter()
        .find(|options| config::isset(options, name))
        .map_or_else(
            || default.into(),
            |options| config::get(options, name).clone(),
        )
}

/// The parameter with the template of a component without its own.
fn default_template(container: &mut ContainerBuilder) -> Result<Value> {
    container.get_parameter("sylius_ui.twig_ux.component_default_template")
}

/// `LiveComponentTagPass`: each `sylius.live_component.*` is a live
/// component of Twig, with the options of its group.
pub fn tag_live_components(container: &mut ContainerBuilder) -> Result<()> {
    let groups = container.get_parameter("sylius_ui.twig_ux.live_component_tags")?;
    let groups = groups.as_array().cloned().unwrap_or_default();
    let template = default_template(container)?;
    for (name, group) in &groups {
        let group = group.as_array().cloned().unwrap_or_default();
        for (id, tag) in tagged(
            container,
            &format!("sylius.live_component.{}", config::key(name)),
        )? {
            let options = [&tag, &group];
            if option(&options, "key", Value::Null) == Value::Null {
                require(
                    &tag,
                    &["key"],
                    "The \"key\" attribute is required for the \"sylius.live_component\" tag",
                )?;
            }
            let component = container.get_definition(&id)?;
            component.add_tag(
                "twig.component",
                php_array![
                    "key" => option(&options, "key", Value::Null),
                    "template" => option(&options, "template", template.clone()),
                    "expose_public_props" => option(&options, "expose_public_props", true),
                    "attributes_var" => option(&options, "attributes_var", "attributes"),
                    "default_action" => option(&options, "default_action", Value::Null),
                    "live" => true,
                    "csrf" => option(&options, "csrf", true),
                    "route" => option(&options, "route", Value::Null),
                    "method" => option(&options, "method", "post"),
                    "url_reference_type" => option(&options, "url_reference_type", ABSOLUTE_PATH),
                ],
            );
            component.add_tag("controller.service_arguments", PhpArray::new());
        }
    }
    Ok(())
}

/// `TwigComponentTagPass`: each `sylius.twig_component` is a component of
/// Twig.
pub fn tag_twig_components(container: &mut ContainerBuilder) -> Result<()> {
    let template = default_template(container)?;
    for (id, tag) in tagged(container, "sylius.twig_component")? {
        require(
            &tag,
            &["key"],
            "The \"key\" attribute is required for the \"sylius.twig_component\" tag",
        )?;
        container.get_definition(&id)?.add_tag(
            "twig.component",
            php_array![
                "key" => option(&[&tag], "key", Value::Null),
                "template" => option(&[&tag], "template", template.clone()),
                "expose_public_props" => option(&[&tag], "expose_public_props", true),
                "attributes_var" => option(&[&tag], "attributes_var", "attributes"),
            ],
        );
    }
    Ok(())
}

/// `UxIconsIconFinderPass`: the icons are found with the plain file
/// loader of Twig, not with the one of the themes.
pub fn replace_icon_finder_environment(container: &mut ContainerBuilder) -> Result<()> {
    let finder = ICON_FINDERS
        .into_iter()
        .find(|id| container.has_definition(id));
    let Some(finder) = finder.filter(|_| container.has(LOADER)) else {
        return Ok(());
    };
    let environment = Definition::new(Some("Twig\\Environment"), PhpArray::new());
    environment.set_arguments(php_array![reference(LOADER)]);
    environment.set_public(false);
    container.set_definition(ENVIRONMENT, environment)?;
    container
        .get_definition(finder)?
        .replace_argument(0, reference(ENVIRONMENT))?;
    Ok(())
}
