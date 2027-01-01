//! `GridConfigurationRemovalsHandler`.
//!
//! Upstream: sylius/grid-bundle/src/Component/Configuration/GridConfigurationRemovalsHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Grid\Configuration\GridConfigurationRemovalsHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Grid\Configuration\GridConfigurationRemovalsHandlerInterface",
        ])
        .method("handle(array $gridConfiguration): array", handle)
        .register();
}

/// `handle()`.
fn handle(_: &Value, args: &[Value]) -> Outcome {
    let mut grid_configuration = args[0].clone();
    if !grid_configuration.has_item(&Value::from("removals"))? {
        return Ok(grid_configuration);
    }
    let removals = grid_configuration.item(&Value::from("removals"))?;
    handle_removals(&mut grid_configuration, &removals)?;
    php::unset(&mut grid_configuration, &Value::from("removals"))?;
    Ok(grid_configuration)
}

/// `handleRemovals()`, which changes the configuration of the caller.
fn handle_removals(grid_configuration: &mut Value, removals: &Value) -> Outcome<()> {
    for (type_, name) in removals.pairs()? {
        if !matches!(name, Value::Array(_)) {
            php::unset(grid_configuration, &name)?;
        } else if grid_configuration.has_item(&type_)? {
            let mut sub_configuration = grid_configuration.item(&type_)?;
            handle_removals(&mut sub_configuration, &name)?;
            php::assign(grid_configuration, &[Some(type_)], sub_configuration)?;
        }
    }
    Ok(())
}
