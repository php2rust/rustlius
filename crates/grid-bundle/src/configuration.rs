//! The configuration `sylius_grid`.
//!
//! Upstream: sylius/grid-bundle
//! src/Bundle/DependencyInjection/Configuration.php

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use symfony_config::Error;
use symfony_config::definition::builder::node_builder::BuilderParent;
use symfony_config::definition::builder::{ArrayNodeDefinition, NodeBuilder, TreeBuilder};

/// The driver of a grid that names none.
const DEFAULT_DRIVER: &str = "doctrine/orm";

/// `getConfigTreeBuilder()`.
pub fn tree() -> Result<TreeBuilder, Error> {
    let tree = TreeBuilder::new("sylius_grid")?;
    let root = tree.get_root_node().children();
    root.array_node("drivers", None)?
        .set_deprecated(
            "sylius/grid-bundle",
            "1.15",
            "Drivers config is deprecated and will be removed in 2.0, register drivers using tagged service \"sylius.grid_driver\" instead.",
        )
        .default_value(PhpArray::new())?
        .enum_prototype()?
        .values(vec![
            Value::from(DEFAULT_DRIVER),
            Value::from("doctrine/phpcr-odm"),
        ])?;
    let templates = root
        .array_node("templates", None)?
        .add_defaults_if_not_set()
        .children();
    for name in ["filter", "action", "bulk_action"] {
        templates
            .array_node(name, None)?
            .use_attribute_as_key("name", true)
            .scalar_prototype()?;
    }
    let grid = root
        .array_node("grids", None)?
        .use_attribute_as_key("code", true)
        .array_prototype()?
        .children();
    add_grid(&grid)?;
    Ok(tree)
}

/// The options of one grid.
fn add_grid<P: BuilderParent>(grid: &NodeBuilder<P>) -> Result<(), Error> {
    grid.scalar_node("extends")?.cannot_be_empty()?;
    grid.scalar_node("provider")?.cannot_be_empty()?;
    let driver = grid
        .array_node("driver", None)?
        .add_defaults_if_not_set()
        .children();
    driver
        .scalar_node("name")?
        .cannot_be_empty()?
        .default_value(DEFAULT_DRIVER)?;
    add_options(&driver, "options")?.default_value(PhpArray::new())?;
    grid.array_node("sorting", None)?
        .perform_no_deep_merging()
        .use_attribute_as_key("name", true)
        .enum_prototype()?
        .values(vec![Value::from("asc"), Value::from("desc")])?
        .cannot_be_empty()?;
    let limits = grid.array_node("limits", None)?.perform_no_deep_merging();
    limits.integer_prototype()?;
    limits.default_value(php_array![10, 25, 50])?;
    add_fields(grid)?;
    add_filters(grid)?;
    add_actions(grid)?;
    grid.array_node("removals", None)?.ignore_extra_keys(false);
    Ok(())
}

/// Options that a later configuration replaces as a whole.
fn add_options<P: BuilderParent>(
    builder: &NodeBuilder<P>,
    name: &str,
) -> Result<ArrayNodeDefinition<NodeBuilder<P>>, Error> {
    let options = builder.array_node(name, None)?.perform_no_deep_merging();
    options.variable_prototype()?;
    Ok(options)
}

fn add_fields<P: BuilderParent>(grid: &NodeBuilder<P>) -> Result<(), Error> {
    let field = grid
        .array_node("fields", None)?
        .use_attribute_as_key("name", true)
        .array_prototype()?
        .children();
    field
        .scalar_node("type")?
        .is_required()?
        .cannot_be_empty()?;
    field.scalar_node("label")?.cannot_be_empty()?;
    field.scalar_node("path")?.cannot_be_empty()?;
    field.scalar_node("sortable")?;
    field.scalar_node("enabled")?.default_true()?;
    field.scalar_node("position")?.default_value(100)?;
    add_options(&field, "options")?;
    Ok(())
}

fn add_filters<P: BuilderParent>(grid: &NodeBuilder<P>) -> Result<(), Error> {
    let filter = grid
        .array_node("filters", None)?
        .use_attribute_as_key("name", true)
        .array_prototype()?
        .children();
    filter
        .scalar_node("type")?
        .is_required()?
        .cannot_be_empty()?;
    filter.scalar_node("label")?.cannot_be_empty()?;
    filter.scalar_node("enabled")?.default_true()?;
    filter.scalar_node("template")?;
    filter.scalar_node("position")?.default_value(100)?;
    add_options(&filter, "options")?;
    add_options(&filter, "form_options")?;
    filter.variable_node("default_value")?;
    Ok(())
}

fn add_actions<P: BuilderParent>(grid: &NodeBuilder<P>) -> Result<(), Error> {
    let action = grid
        .array_node("actions", None)?
        .use_attribute_as_key("name", true)
        .array_prototype()?
        .use_attribute_as_key("name", true)
        .array_prototype()?
        .children();
    action.scalar_node("type")?.is_required()?;
    action.scalar_node("label")?;
    action.scalar_node("enabled")?.default_true()?;
    action.scalar_node("template")?;
    action.scalar_node("icon")?;
    action.scalar_node("position")?.default_value(100)?;
    add_options(&action, "options")?;
    Ok(())
}
