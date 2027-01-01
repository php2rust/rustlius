//! The configuration `sylius_attribute`.
//!
//! Upstream: sylius/attribute-bundle DependencyInjection/Configuration.php

use resource_bundle::resource_node::{ClassNode, add_classes, add_driver, add_resources};
use symfony_config::Error;
use symfony_config::definition::builder::TreeBuilder;

use crate::ALIAS;
use crate::resources::RESOURCES;

/// The classes of the value of an attribute.
const VALUE: [ClassNode; 6] = [
    ClassNode::without_default("model").required(),
    ClassNode::without_default("interface").required(),
    ClassNode::new(
        "controller",
        "Sylius\\Bundle\\ResourceBundle\\Controller\\ResourceController",
    ),
    ClassNode::new(
        "repository",
        "Sylius\\Bundle\\AttributeBundle\\Doctrine\\ORM\\AttributeValueRepository",
    ),
    ClassNode::new("factory", "Sylius\\Resource\\Factory\\Factory").or_empty(),
    ClassNode::without_default("form"),
];

/// `getConfigTreeBuilder()`.
pub fn tree() -> Result<TreeBuilder, Error> {
    let tree = TreeBuilder::new(ALIAS)?;
    let root = tree.get_root_node().add_defaults_if_not_set().children();
    add_driver(&root)?;
    let subject = root
        .array_node("resources", None)?
        .use_attribute_as_key("name", true)
        .array_prototype()?
        .children();
    subject.scalar_node("subject")?.is_required()?;
    add_resources(&subject, &RESOURCES)?;
    let value = subject
        .array_node("attribute_value", None)?
        .is_required()?
        .add_defaults_if_not_set()
        .children();
    add_classes(&value, &VALUE)?;
    Ok(tree)
}
