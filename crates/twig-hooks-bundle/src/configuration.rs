//! The configuration `sylius_twig_hooks`.
//!
//! Upstream: sylius/twig-hooks src/DependencyInjection/Configuration.php

use package_bundle::validation::is_no_string;
use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use symfony_config::definition::builder::TreeBuilder;
use symfony_config::{Class, Error};
use symfony_dependency_injection::bundle_support::config;

use crate::hookables::{COMPONENT, DISABLED, TEMPLATE};

/// `getConfigTreeBuilder()`.
pub fn tree() -> Result<TreeBuilder, Error> {
    let tree = TreeBuilder::new("sylius_twig_hooks")?;
    let root = tree.get_root_node().children();
    root.boolean_node("enable_autoprefixing")?.default_false()?;
    root.scalar_node("hook_name_section_separator")?
        .default_false()?;
    root.array_node("supported_hookable_types", None)?
        .use_attribute_as_key("type", true)
        .default_value(php_array![
            "template" => TEMPLATE,
            "component" => COMPONENT,
            "disabled" => DISABLED,
        ])?
        .scalar_prototype()?;
    let hookable = root
        .array_node("hooks", None)?
        .use_attribute_as_key("_name", true)
        .array_prototype()?
        .use_attribute_as_key("_name", true)
        .array_prototype()?;
    hookable
        .before_normalization()
        .always_then(|hookable| Ok(add_type(hookable)))
        .end()?;
    hookable.validate().always_then(check).end()?;
    let options = hookable.can_be_disabled(None)?.children();
    for name in ["type", "component", "template"] {
        options.scalar_node(name)?.default_null()?;
    }
    for name in ["context", "props", "configuration"] {
        options
            .array_node(name, None)?
            .default_value(PhpArray::new())?
            .use_attribute_as_key("name", true)
            .variable_prototype()?;
    }
    options.integer_node("priority")?.default_null()?;
    options
        .scalar_node("condition")?
        .default_null()?
        .validate()
        .always_then(check_condition)
        .end()?;
    Ok(tree)
}

/// The type comes from what is given.
fn add_type(hookable: Value) -> Value {
    let Some(array) = hookable.as_array() else {
        return hookable;
    };
    let type_ = if config::get(array, "enabled") == &Value::Bool(false) {
        "disabled"
    } else if config::isset(array, "component") {
        "component"
    } else if config::isset(array, "template") {
        "template"
    } else {
        return hookable;
    };
    let mut array = array.clone();
    array.insert("type", Value::from(type_));
    Value::from(array)
}

fn check(hookable: Value) -> Result<Value, Error> {
    let array = hookable.as_array().cloned().unwrap_or_default();
    let has_component = config::isset(&array, "component");
    let has_template = config::isset(&array, "template");
    let is_enabled = !config::isset(&array, "enabled") || config::truthy(&array, "enabled");
    let message = if has_component && has_template {
        "You cannot define both \"component\" and \"template\" at the same time."
    } else if is_enabled && !has_component && !has_template {
        "You must define either \"component\" or \"template\" for enabled hookables."
    } else if !has_component && !config::array(&array, "props").is_empty() {
        "\"Props\" cannot be defined for non-component hookables."
    } else {
        return Ok(hookable);
    };
    Err(Error::new(Class::InvalidArgument, message.to_owned()))
}

fn check_condition(condition: Value) -> Result<Value, Error> {
    if condition.is_null()
        || (!is_no_string(&condition) && config::string(&condition).starts_with("@="))
    {
        return Ok(condition);
    }
    Err(Error::new(
        Class::InvalidArgument,
        format!(
            "The \"condition\" value must be an expression prefixed with \"@=\". Got \"{}\".",
            condition.debug_type()
        ),
    ))
}
