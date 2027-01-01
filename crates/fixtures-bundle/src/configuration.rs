//! The configuration `sylius_fixtures`.
//!
//! Upstream: sylius/fixtures-bundle DependencyInjection/Configuration.php

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use symfony_config::Error;
use symfony_config::definition::builder::node_builder::BuilderParent;
use symfony_config::definition::builder::{ArrayNodeDefinition, TreeBuilder};
use symfony_dependency_injection::bundle_support::config;

/// `getConfigTreeBuilder()`.
pub fn tree() -> Result<TreeBuilder, Error> {
    let tree = TreeBuilder::new("sylius_fixtures")?;
    let suite = tree
        .get_root_node()
        .children()
        .array_node("suites", None)?
        .use_attribute_as_key("name", true)
        .array_prototype()?;
    suite.validate().if_array().then(name_fixtures).end()?;
    let parts = suite.children();
    let fixture = parts
        .array_node("fixtures", None)?
        .use_attribute_as_key("alias", true)
        .array_prototype()?;
    fixture.children().scalar_node("name")?.cannot_be_empty()?;
    add_attributes(&fixture)?;
    let listener = parts
        .array_node("listeners", None)?
        .use_attribute_as_key("name", true)
        .array_prototype()?;
    add_attributes(&listener)?;
    Ok(tree)
}

/// A fixture without a name has the one of its key.
#[expect(clippy::unnecessary_wraps, reason = "the signature of the callback")]
fn name_fixtures(suite: Value) -> Result<Value, Error> {
    let Some(array) = suite
        .as_array()
        .filter(|suite| config::isset(suite, "fixtures"))
    else {
        return Ok(suite);
    };
    let mut array = array.clone();
    let mut fixtures = PhpArray::new();
    for (key, fixture) in &config::array(&array, "fixtures") {
        let mut fixture = fixture.as_array().cloned().unwrap_or_default();
        if !config::isset(&fixture, "name") {
            fixture.insert("name", Value::from(key.clone()));
        }
        fixtures.insert(key.clone(), Value::from(fixture));
    }
    array.insert("fixtures", Value::from(fixtures));
    Ok(Value::from(array))
}

/// The priority and the options of a fixture or a listener.
fn add_attributes<P: BuilderParent>(node: &ArrayNodeDefinition<P>) -> Result<(), Error> {
    let attributes = node.can_be_unset(true).children();
    attributes.integer_node("priority")?.default_value(0)?;
    let options = attributes
        .array_node("options", None)?
        .add_default_children_if_none_set(Value::Null)?;
    options
        .validate()
        .if_true_with(|values| {
            values
                .as_array()
                .is_some_and(|values| values.values().any(|value| value.as_array().is_none()))
        })
        .then_invalid("Options have to be an array!")
        .end()?;
    options
        .before_normalization()
        .always_then(|value| Ok(Value::from(php_array![value])))
        .end()?;
    options
        .variable_prototype()?
        .cannot_be_empty()?
        .default_value(PhpArray::new())?;
    Ok(())
}
