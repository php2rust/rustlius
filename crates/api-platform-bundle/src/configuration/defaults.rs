//! `defaults`: the options that each resource and operation has.
//!
//! The class of a global parameter is not checked: the configuration does
//! not know the classes of the application.
//!
//! Upstream: api-platform/symfony Bundle/DependencyInjection/Configuration.php

use php2rs_compatibility_tools::value::{PhpArray, Value};
use symfony_config::Error;
use symfony_config::definition::builder::NodeBuilder;
use symfony_config::definition::builder::node_builder::BuilderParent;
use symfony_dependency_injection::bundle_support::config;
use symfony_serializer::name_converter::{
    CamelCaseToSnakeCaseNameConverter, NameConverterInterface as _,
};

use super::invalid;
use crate::names::{OPERATION, PARAMETER, RESOURCE};

/// The options that need objects.
const OBJECTS: [&str; 5] = [
    "mcp",
    "graph_ql_operations",
    "state_options",
    "links",
    "openapi",
];

/// `addDefaultsSection()`.
pub fn add<P: BuilderParent>(options: &NodeBuilder<P>) -> Result<(), Error> {
    let defaults = options
        .array_node("defaults", None)?
        .ignore_extra_keys(false);
    defaults
        .before_normalization()
        .always_then(convert_names)
        .end()?;
    defaults.validate().always_then(refuse_objects).end()?;
    let children = defaults.children();
    for name in RESOURCE.iter().chain(&OPERATION) {
        children.variable_node(name)?;
    }
    let parameter = children
        .array_node("parameters", None)?
        .info("Global parameters applied to all resources and operations.")
        .use_attribute_as_key("parameter_class", true)
        .array_prototype()?
        .ignore_extra_keys(false)
        .children();
    parameter
        .scalar_node("class")?
        .cannot_be_empty()?
        .info("The parameter class for a named global parameter entry.");
    for name in PARAMETER {
        parameter.variable_node(name)?;
    }
    Ok(())
}

/// The names in `snake_case`.
fn convert_names(defaults: Value) -> Result<Value, Error> {
    let Some(options) = defaults.as_array() else {
        return Ok(defaults);
    };
    let converter = CamelCaseToSnakeCaseNameConverter::default();
    let mut converted = PhpArray::new();
    for (name, value) in options {
        let name = converter
            .normalize(&config::key(name), None, None, &PhpArray::new())
            .map_err(|error| invalid(error.to_string()))?;
        converted.insert(name.as_str(), value.clone());
    }
    Ok(Value::Array(converted))
}

fn refuse_objects(defaults: Value) -> Result<Value, Error> {
    for name in OBJECTS {
        let value = config::at(&defaults, name);
        let is_allowed = value.is_null() || name == "openapi" && matches!(value, Value::Bool(_));
        if !is_allowed {
            return Err(invalid(format!(
                "The \"defaults.{name}\" option is not supported, it needs objects. Set it on the resources instead."
            )));
        }
    }
    Ok(defaults)
}
