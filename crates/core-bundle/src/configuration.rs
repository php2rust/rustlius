//! The configuration `sylius_core`.
//!
//! Upstream: sylius/core-bundle DependencyInjection/Configuration.php

use package_bundle::validation::is_no_interval;
use php2rs_compatibility_tools::value::ops::to_int;
use php2rs_compatibility_tools::value::{PhpArray, Value};
use resource_bundle::resource_node::{add_driver, add_resources_section};
use symfony_config::Error;
use symfony_config::definition::builder::node_builder::BuilderParent;
use symfony_config::definition::builder::{ArrayNodeDefinition, NodeBuilder, TreeBuilder};

use crate::ALIAS;
use crate::resources::RESOURCES;

/// The children of the root.
type Root = NodeBuilder<ArrayNodeDefinition<TreeBuilder>>;

/// `getConfigTreeBuilder()`.
pub fn tree() -> Result<TreeBuilder, Error> {
    let tree = TreeBuilder::new(ALIAS)?;
    let root = tree.get_root_node().add_defaults_if_not_set().children();
    add_driver(&root)?;
    root.boolean_node("prepend_doctrine_migrations")?
        .default_true()?;
    root.boolean_node("shipping_address_based_taxation")?
        .default_false()?;
    root.boolean_node("order_by_identifier")?.default_false()?;
    root.boolean_node("process_shipments_before_recalculating_prices")?
        .set_deprecated(
            "sylius/sylius",
            "1.10",
            "The \"%path%.%node%\" parameter is deprecated and will be removed in 2.0.",
        )
        .default_false()?;
    root.integer_node("order_token_length")?
        .default_value(64_i64)?
        .min(1)?
        .max(255)?;
    root.integer_node("max_int_value")?
        .default_value(2_147_483_647_i64)?;
    add_orders_statistics(&root)?;
    add_batch_size(&root, "catalog_promotions")?;
    add_batch_size(&root, "price_history")?;
    root.array_node("filesystem", None)?
        .add_defaults_if_not_set()
        .children()
        .scalar_node("adapter")?
        .default_value("default")?
        .validate()
        .if_not_in_array(vec![Value::from("default"), Value::from("flysystem")])
        .then_invalid("Expected adapter \"default\" or \"flysystem\", but %s passed.")
        .end()?;
    add_list(
        &root,
        "allowed_images_mime_types",
        &["image/jpeg", "image/png", "image/gif", "image/webp"],
    )?;
    let checkout = root
        .array_node("checkout", None)?
        .add_defaults_if_not_set()
        .children();
    let payment = checkout
        .array_node("payment", None)?
        .add_defaults_if_not_set()
        .children();
    add_list(&payment, "allowed_states", &["new", "cart"])?;
    add_grid(&root)?;
    add_telemetry(&root)?;
    add_resources_section(&root, &RESOURCES)?;
    Ok(tree)
}

/// A list of texts with a default.
fn add_list<P: BuilderParent + Clone>(
    parent: &NodeBuilder<P>,
    name: &str,
    default: &[&str],
) -> Result<(), Error> {
    let list = parent.array_node(name, None)?;
    list.prototype("scalar")?;
    list.default_value(PhpArray::list(
        default.iter().map(|text| Value::from(*text)),
    ))?;
    Ok(())
}

/// The periods of the sales statistics.
fn add_orders_statistics(root: &Root) -> Result<(), Error> {
    let interval = root
        .array_node("orders_statistics", None)?
        .children()
        .array_node("intervals_map", None)?
        .use_attribute_as_key("type", true)
        .array_prototype()?
        .children();
    interval
        .scalar_node("interval")?
        .cannot_be_empty()?
        .validate()
        .if_true_with(is_no_interval)
        .then_invalid(
            "Invalid format for interval \"%s\". Expected a string compatible with DateInterval.",
        )
        .end()?;
    interval.scalar_node("period_format")?.cannot_be_empty()?;
    Ok(())
}

/// How many products one step changes.
fn add_batch_size(root: &Root, name: &str) -> Result<(), Error> {
    root.array_node(name, None)?
        .add_defaults_if_not_set()
        .children()
        .integer_node("batch_size")?
        .default_value(100_i64)?
        .validate()
        .if_true_with(|size| to_int(size) <= 0)
        .then_invalid("Expected value bigger than 0, but got %s.")
        .end()?;
    Ok(())
}

/// Which grids use the old files.
fn add_grid(root: &Root) -> Result<(), Error> {
    let grid = root
        .array_node("grid", None)?
        .add_defaults_if_not_set()
        .children();
    grid.boolean_node("use_legacy_config")?.default_null()?;
    grid.array_node("grids", None)?
        .use_attribute_as_key("grid_code", true)
        .array_prototype()?
        .children()
        .boolean_node("use_legacy_config")?
        .default_true()?;
    Ok(())
}

/// The options of the telemetry, which has no effect in this port.
fn add_telemetry(root: &Root) -> Result<(), Error> {
    let telemetry = root
        .array_node("telemetry", None)?
        .add_defaults_if_not_set()
        .children();
    for name in ["enabled", "business", "technical", "plugins"] {
        telemetry.boolean_node(name)?.default_true()?;
    }
    telemetry.scalar_node("salt")?.default_null()?;
    telemetry
        .scalar_node("url")?
        .default_value("https://prism.sylius.com/telemetry")?;
    telemetry
        .integer_node("query_timeout")?
        .default_value(60_000_i64)?
        .min(1000)?;
    Ok(())
}
