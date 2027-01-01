//! `AsGridMutator`.
//!
//! Upstream: sylius/grid-bundle/src/Component/Attribute/AsGridMutator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Grid\Attribute\AsGridMutator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("readonly string $grid")
        .property("readonly ?int $priority")
        .method(
            "__construct(string $grid, ?int $priority = null)",
            constructor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("grid", args[0].clone())?;
    this.set("priority", args[1].clone())?;
    Ok(Value::Null)
}
