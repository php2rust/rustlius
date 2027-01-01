//! `AsField`.
//!
//! Upstream: sylius/grid-bundle/src/Component/Attribute/AsField.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Grid\Attribute\AsField";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("readonly ?string $type")
        .method("__construct(?string $type = null)", constructor)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("type", args[0].clone())?;
    Ok(Value::Null)
}
