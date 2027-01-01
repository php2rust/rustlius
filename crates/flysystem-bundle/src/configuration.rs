//! The configuration `flysystem`.
//!
//! Upstream: league/flysystem-bundle DependencyInjection/Configuration.php

use php2rs_compatibility_tools::value::{PhpArray, Value};
use symfony_config::Error;
use symfony_config::definition::builder::TreeBuilder;
use symfony_dependency_injection::bundle_support::config;

use crate::adapter::Adapter;

/// `getConfigTreeBuilder()`.
pub fn tree() -> Result<TreeBuilder, Error> {
    let tree = TreeBuilder::new("flysystem")?;
    let storages = tree
        .get_root_node()
        .fix_xml_config("storage", None)
        .children()
        .array_node("storages", None)?
        .use_attribute_as_key("name", true)
        .default_value(PhpArray::new())?;
    let storage = storages.array_prototype()?.perform_no_deep_merging();
    let options = storage.children();
    options.scalar_node("adapter")?;
    options
        .array_node("options", None)?
        .default_value(PhpArray::new())?
        .variable_prototype()?;
    for adapter in Adapter::ALL {
        let node = options.array_node(adapter.name(), None)?;
        adapter.configure(&node.can_be_unset(true).children())?;
    }
    options.scalar_node("service")?;
    for name in ["visibility", "directory_visibility", "retain_visibility"] {
        options.scalar_node(name)?.default_null()?;
    }
    for (name, default) in [("case_sensitive", true), ("disable_asserts", false)] {
        options
            .boolean_node(name)?
            .default_value(default)?
            .set_deprecated(
                "league/flysystem-bundle",
                "3.5",
                &format!("The \"{name}\" option is deprecated and will be removed in 4.0."),
            );
    }
    options
        .array_node("public_url", None)?
        .before_normalization()
        .cast_to_array()
        .end()?
        .default_value(PhpArray::new())?
        .scalar_prototype()?;
    for name in [
        "path_normalizer",
        "public_url_generator",
        "temporary_url_generator",
    ] {
        options.scalar_node(name)?.default_null()?;
    }
    options.boolean_node("read_only")?.default_false()?;
    storage
        .validate()
        .if_true_with(has_not_one_adapter)
        .then_invalid("You must configure exactly one adapter per storage using either the legacy format (adapter + options), the new config format, or a custom service reference")
        .end()?;
    Ok(tree)
}

/// `validateAdapterConfiguration()`.
fn has_not_one_adapter(storage: &Value) -> bool {
    let Some(storage) = storage.as_array() else {
        return true;
    };
    let count = Adapter::ALL
        .into_iter()
        .map(Adapter::name)
        .chain(["adapter", "service"])
        .filter(|name| config::isset(storage, name))
        .count();
    count != 1
}
