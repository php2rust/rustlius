//! `AsFilter`.
//!
//! Upstream: sylius/grid-bundle/src/Component/Attribute/AsFilter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Grid\Attribute\AsFilter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("readonly string $formType")
        .property("readonly ?string $type")
        .property("readonly ?string $template")
        .method(
            "__construct(string $formType, ?string $type = null, ?string $template = null)",
            constructor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("formType", args[0].clone())?;
    this.set("type", args[1].clone())?;
    this.set("template", args[2].clone())?;
    Ok(Value::Null)
}
