//! `ProductVariantCreated`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Event/ProductVariantCreated.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Event\ProductVariantCreated";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("string $code")
        .method("__construct(string $code)", constructor)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("code", args[0].clone())?;
    Ok(Value::Null)
}
