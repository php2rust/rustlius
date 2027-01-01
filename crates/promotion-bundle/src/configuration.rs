//! The configuration `sylius_promotion`.
//!
//! Upstream: sylius/promotion-bundle DependencyInjection/Configuration.php

use resource_bundle::resource_node::{add_driver, add_resources, add_validation_groups};
use symfony_config::Error;
use symfony_config::definition::builder::TreeBuilder;

use crate::ALIAS;
use crate::resources::RESOURCES;

/// `getConfigTreeBuilder()`.
pub fn tree() -> Result<TreeBuilder, Error> {
    let tree = TreeBuilder::new(ALIAS)?;
    let root = tree.get_root_node().add_defaults_if_not_set().children();
    for name in [
        "promotion_action",
        "promotion_rule",
        "catalog_promotion_action",
        "catalog_promotion_scope",
    ] {
        add_validation_groups(&root, name)?;
    }
    add_driver(&root)?;
    let resources = root
        .array_node("resources", None)?
        .is_required()?
        .add_defaults_if_not_set()
        .children();
    resources
        .array_node("promotion_subject", None)?
        .is_required()?
        .children()
        .array_node("classes", None)?
        .is_required()?
        .children()
        .scalar_node("model")?
        .is_required()?
        .cannot_be_empty()?;
    add_resources(&resources, &RESOURCES)?;
    Ok(tree)
}
