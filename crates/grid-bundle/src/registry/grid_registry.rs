//! `GridRegistry`.
//!
//! Upstream: sylius/grid-bundle/src/Bundle/Registry/GridRegistry.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\GridBundle\Registry\GridRegistry";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\GridBundle\Registry\GridRegistryInterface"])
        .import(&[
            r"Sylius\Bundle\GridBundle\Grid\GridInterface",
            r"Symfony\Component\DependencyInjection\ServiceLocator",
        ])
        .property("private readonly ServiceLocator $gridLocator")
        .method("__construct(ServiceLocator $gridLocator)", constructor)
        .method(
            r"getGrid(string $code): GridInterface|\Sylius\Component\Grid\GridInterface|null",
            get_grid,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("gridLocator", args[0].clone())?;
    Ok(Value::Null)
}

/// `getGrid()`.
fn get_grid(this: &Value, args: &[Value]) -> Outcome {
    let code = &args[0];
    Ok(
        if this.get("gridLocator")?.call("has", &[code])?.is_truthy() {
            this.get("gridLocator")?.call("get", &[code])?
        } else {
            Value::Null
        },
    )
}
