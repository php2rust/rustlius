//! The configuration `sylius_payment`.
//!
//! Upstream: sylius/payment-bundle DependencyInjection/Configuration.php

use php2rs_compatibility_tools::value::Value;
use resource_bundle::resource_node::{add_driver, add_resources_section, add_validation_groups};
use symfony_config::Error;
use symfony_config::definition::builder::node_builder::BuilderParent;
use symfony_config::definition::builder::{NodeBuilder, TreeBuilder};
use symfony_deprecation_contracts::trigger_deprecation;

use crate::ALIAS;
use crate::resources::RESOURCES;

const ALL_CLASSES: &str = "Allowing all classes during payment data decryption by setting \"sylius_payment.encryption.allowed_classes\" to \"true\" is deprecated and will not be the default in Sylius 3.0. Set it to \"false\" or provide an explicit list of allowed class-strings.";

/// `getConfigTreeBuilder()`.
pub fn tree() -> Result<TreeBuilder, Error> {
    let tree = TreeBuilder::new(ALIAS)?;
    let root = tree.get_root_node().add_defaults_if_not_set().children();
    add_driver(&root)?;
    add_encryption(&root)?;
    root.array_node("gateways", None)?
        .use_attribute_as_key("name", true)
        .scalar_prototype()?;
    add_validation_groups(&root, "gateway_config")?;
    root.array_node("payment_request", None)?
        .add_defaults_if_not_set()
        .children()
        .array_node("states_to_be_cancelled_when_payment_method_changed", None)?
        .scalar_prototype()?;
    add_resources_section(&root, &RESOURCES)?;
    Ok(tree)
}

fn add_encryption<P: BuilderParent + Clone>(root: &NodeBuilder<P>) -> Result<(), Error> {
    let encryption = root
        .array_node("encryption", None)?
        .add_defaults_if_not_set()
        .children();
    encryption.boolean_node("enabled")?.default_true()?;
    encryption.boolean_node("strict_mode")?.default_false()?;
    encryption
        .array_node("disabled_for_factories", None)?
        .scalar_prototype()?;
    encryption
        .variable_node("allowed_classes")?
        .info("Classes allowed during decryption (unserialize). Use \"true\" to allow all classes, \"false\" to allow none, or a list of class-strings to allow only specific ones.")
        .default_true()?
        .validate()
        .if_true_with(|value| !matches!(value, Value::Bool(_) | Value::Array(_)))
        .then_invalid("The \"allowed_classes\" must be a boolean or a list of class-strings, got %s.")
        .end()?
        .validate()
        .if_true_with(|value| *value == Value::Bool(true))
        .then(|value| {
            trigger_deprecation(b"sylius/payment-bundle", b"2.3", ALL_CLASSES.as_bytes());
            Ok(value.clone())
        })
        .end()?;
    Ok(())
}
