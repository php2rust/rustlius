//! The configuration `sylius_review`.
//!
//! Upstream: sylius/review-bundle DependencyInjection/Configuration.php

use resource_bundle::resource_node::{ClassNode, add_classes, add_driver, add_resources};
use symfony_config::Error;
use symfony_config::definition::builder::TreeBuilder;

use crate::ALIAS;
use crate::resources::RESOURCES;

/// The classes of a review.
const REVIEW: [ClassNode; 6] = [
    ClassNode::without_default("model").required().or_empty(),
    ClassNode::new(
        "interface",
        "Sylius\\Component\\Review\\Model\\ReviewInterface",
    ),
    ClassNode::new(
        "controller",
        "Sylius\\Bundle\\ResourceBundle\\Controller\\ResourceController",
    ),
    ClassNode::without_default("repository"),
    ClassNode::new("factory", "Sylius\\Resource\\Factory\\Factory"),
    ClassNode::new(
        "form",
        "Sylius\\Bundle\\ReviewBundle\\Form\\Type\\ReviewType",
    ),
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
    let review = subject
        .array_node("review", None)?
        .is_required()?
        .add_defaults_if_not_set()
        .children();
    add_classes(&review, &REVIEW)?;
    add_resources(&subject, &RESOURCES)?;
    Ok(tree)
}
