//! `GridConfig`.
//!
//! Upstream: sylius/grid-bundle/src/Bundle/Config/GridConfig.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\GridBundle\Config\GridConfig";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\GridBundle\Config\GridConfigInterface"])
        .import(&[r"Sylius\Component\Grid\Builder\GridBuilderInterface"])
        .property("private array $grids = []")
        .method(
            "addGrid(GridBuilderInterface $gridBuilder): GridConfigInterface",
            add_grid,
        )
        .method("toArray(): array", to_array)
        .method("getExtensionAlias(): string", get_extension_alias)
        .register();
}

/// `addGrid()`.
fn add_grid(this: &Value, args: &[Value]) -> Outcome {
    let grid_builder = &args[0];
    this.assign_item(
        "grids",
        &[Some(grid_builder.call("getName", &[])?)],
        grid_builder.clone(),
    )?;
    Ok(this.clone())
}

/// `toArray()`.
fn to_array(this: &Value, _: &[Value]) -> Outcome {
    if !ops::less(&Value::from(0), &php::count(&[&this.get("grids")?])?) {
        return Ok(Value::from(PhpArray::new()));
    }
    let mut output = Value::from(php_array!["grids" => Value::from(PhpArray::new())]);
    for (name, grid_builder) in this.get("grids")?.pairs()? {
        php::assign(
            &mut output,
            &[Some("grids".into()), Some(name.clone())],
            grid_builder.call("toArray", &[])?,
        )?;
    }
    Ok(output)
}

/// `getExtensionAlias()`.
fn get_extension_alias(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_grid".into())
}
