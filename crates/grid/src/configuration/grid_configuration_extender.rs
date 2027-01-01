//! `GridConfigurationExtender`.
//!
//! Upstream: sylius/grid-bundle/src/Component/Configuration/GridConfigurationExtender.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Grid\Configuration\GridConfigurationExtender";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Grid\Configuration\GridConfigurationExtenderInterface"])
        .method(
            "extends(array $gridConfiguration, array $parentGridConfiguration): array",
            extends,
        )
        .register();
}

/// `extends()`.
fn extends(_: &Value, args: &[Value]) -> Outcome {
    let grid_configuration = &args[0];
    let mut parent_grid_configuration = args[1].clone();
    php::unset(&mut parent_grid_configuration, &Value::from("sorting"))?;
    let mut configuration =
        match php::array_replace_recursive(&[&parent_grid_configuration, grid_configuration])? {
            value if value.is_truthy() => value,
            _ => Value::from(PhpArray::new()),
        };
    php::unset(&mut configuration, &Value::from("extends"))?;
    Ok(configuration)
}
