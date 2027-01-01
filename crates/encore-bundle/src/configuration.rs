//! The configuration `webpack_encore`.
//!
//! Upstream: symfony/webpack-encore-bundle
//! src/DependencyInjection/Configuration.php

use php2rs_compatibility_tools::value::Value;
use symfony_config::Error;
use symfony_config::definition::builder::TreeBuilder;
use symfony_dependency_injection::bundle_support::config;

/// `getConfigTreeBuilder()`.
pub fn tree() -> Result<TreeBuilder, Error> {
    let tree = TreeBuilder::new("webpack_encore")?;
    let node = tree.get_root_node();
    node.validate()
        .if_true_with(|config| {
            config.as_array().is_some_and(|config| {
                *config::get(config, "output_path") == Value::Bool(false)
                    && !config::truthy(config, "builds")
            })
        })
        .then_invalid("Default build can only be disabled if multiple entry points are defined.")
        .end()?;
    let root = node.children();
    root.scalar_node("output_path")?.is_required()?;
    root.enum_node("crossorigin")?
        .default_false()?
        .values(vec![
            Value::Bool(false),
            Value::from("anonymous"),
            Value::from("use-credentials"),
        ])?;
    root.boolean_node("preload")?.default_false()?;
    root.boolean_node("cache")?.default_false()?;
    root.boolean_node("strict_mode")?.default_true()?;
    for name in ["builds", "script_attributes", "link_attributes"] {
        root.array_node(name, None)?
            .use_attribute_as_key("name", true)
            .normalize_keys(false)
            .scalar_prototype()?;
    }
    Ok(tree)
}
