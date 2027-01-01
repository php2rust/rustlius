//! `GridDefinitionConverterEvent`.
//!
//! Upstream: sylius/grid-bundle/src/Component/Event/GridDefinitionConverterEvent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Grid\Event\GridDefinitionConverterEvent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Contracts\EventDispatcher\Event")
        .import(&[r"Sylius\Component\Grid\Definition\Grid"])
        .property("private Grid $grid")
        .setter("__construct(Grid $grid)", "grid")
        .method("getGrid(): Grid", get_grid)
        .register();
}

/// `getGrid()`.
fn get_grid(this: &Value, _: &[Value]) -> Outcome {
    php::trigger_deprecation(&[
        &Value::from("sylius/grid-bundle"),
        &Value::from("1.16"),
        &Value::from(
            "Grid events are deprecated, use the grid mutators with the \"%s\" attribute \
                 instead.",
        ),
        &Value::from(r"Sylius\Component\Grid\Attribute\AsGridMutator"),
    ])?;
    this.get("grid")
}
