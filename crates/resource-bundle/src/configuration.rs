//! The configuration `sylius_resource`.
//!
//! Upstream: sylius/resource-bundle src/Bundle/DependencyInjection/Configuration.php

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use symfony_config::Error;
use symfony_config::definition::builder::node_builder::BuilderParent;
use symfony_config::definition::builder::{NodeBuilder, TreeBuilder};

use crate::driver::DOCTRINE_ORM;
use crate::resource_node::{ClassNode, add_class_nodes};

const PACKAGE: &str = "sylius/resource-bundle";
const DEPRECATED: &str =
    "The \"%node%\" node at \"%path%\" is deprecated and will be removed in 2.0.";
/// The classes of a resource of the application, or of its translation.
const CLASSES: [ClassNode; 6] = [
    ClassNode::without_default("model").required(),
    ClassNode::without_default("interface"),
    ClassNode::new(
        "controller",
        "Sylius\\Bundle\\ResourceBundle\\Controller\\ResourceController",
    ),
    ClassNode::without_default("repository"),
    ClassNode::new("factory", "Sylius\\Resource\\Factory\\Factory").or_empty(),
    ClassNode::new(
        "form",
        "Sylius\\Bundle\\ResourceBundle\\Form\\Type\\DefaultResourceType",
    ),
];

/// `getConfigTreeBuilder()`.
pub fn tree() -> Result<TreeBuilder, Error> {
    let tree = TreeBuilder::new("sylius_resource")?;
    let root = tree.get_root_node().children();
    add_resources(&root)?;
    add_settings(&root)?;
    root.array_node("translation", None)?
        .can_be_disabled(None)?
        .children()
        .scalar_node("locale_provider")?
        .default_value("sylius.translation_locale_provider.immutable")?
        .cannot_be_empty()?;
    root.array_node("drivers", None)?
        .default_value(PhpArray::new())?
        .enum_prototype()?
        .values(
            [DOCTRINE_ORM, "doctrine/mongodb-odm", "doctrine/phpcr-odm"]
                .map(Value::from)
                .to_vec(),
        )?;

    let mapping = root
        .array_node("mapping", None)?
        .add_defaults_if_not_set()
        .children();
    mapping.array_node("imports", None)?.prototype("scalar")?;
    mapping.array_node("paths", None)?.prototype("scalar")?;
    root.scalar_node("authorization_checker")?
        .default_value("sylius.resource_controller.authorization_checker.disabled")?
        .cannot_be_empty()?;
    root.boolean_node("routing_path_bc_layer")?;
    root.scalar_node("path_segment_name_generator")?
        .default_value("sylius.metadata.path_segment_name_generator.dash")?
        .info("Specify a path name generator to use.");
    Ok(tree)
}

/// `options` and `classes` of a resource.
fn add_options<P: BuilderParent + Clone>(node: &NodeBuilder<P>) -> Result<(), Error> {
    node.variable_node("options")?
        .set_deprecated(PACKAGE, "1.12", DEPRECATED);
    Ok(())
}

fn add_required_classes<P: BuilderParent + Clone>(node: &NodeBuilder<P>) -> Result<(), Error> {
    let classes = node
        .array_node("classes", None)?
        .is_required()?
        .add_defaults_if_not_set()
        .children();
    add_class_nodes(&classes, &CLASSES)
}

fn add_resources<P: BuilderParent + Clone>(root: &NodeBuilder<P>) -> Result<(), Error> {
    let resource = root
        .array_node("resources", None)?
        .use_attribute_as_key("name", true)
        .array_prototype()?
        .children();
    resource
        .scalar_node("driver")?
        .default_value(DOCTRINE_ORM)?;
    add_options(&resource)?;
    resource.scalar_node("templates")?.cannot_be_empty()?;
    resource
        .scalar_node("state_machine_component")?
        .default_null()?;
    add_required_classes(&resource)?;

    let translation = resource.array_node("translation", None)?.children();
    add_options(&translation)?;
    add_required_classes(&translation)
}

fn add_settings<P: BuilderParent + Clone>(root: &NodeBuilder<P>) -> Result<(), Error> {
    let settings = root
        .array_node("settings", None)?
        .add_defaults_if_not_set()
        .children();
    settings.variable_node("paginate")?.default_null()?;
    settings.variable_node("limit")?.default_null()?;
    let allowed = settings.array_node("allowed_paginate", None)?;
    allowed.integer_prototype()?;
    allowed.default_value(php_array![10, 20, 30])?;
    settings
        .integer_node("default_page_size")?
        .default_value(10)?;
    settings
        .scalar_node("default_templates_dir")?
        .default_null()?;
    settings.boolean_node("sortable")?.default_false()?;
    settings.variable_node("sorting")?.default_null()?;
    settings.boolean_node("filterable")?.default_false()?;
    settings.variable_node("criteria")?.default_null()?;
    settings
        .scalar_node("state_machine_component")?
        .default_null()?;
    Ok(())
}
