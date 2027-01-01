//! `InformAboutCartRecalculation`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Command/Cart/InformAboutCartRecalculation.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Command\Cart\InformAboutCartRecalculation";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("readonly string $promotionName")
        .method("__construct(string $promotionName)", constructor)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("promotionName", args[0].clone())?;
    Ok(Value::Null)
}
