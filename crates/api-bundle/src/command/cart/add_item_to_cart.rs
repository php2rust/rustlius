//! `AddItemToCart`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Command/Cart/AddItemToCart.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Command\Cart\AddItemToCart";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ApiBundle\Command\IriToIdentifierConversionAwareInterface"])
        .property("readonly string $orderTokenValue")
        .property("readonly string $productVariantCode")
        .property("readonly int $quantity")
        .method(
            "__construct(string $orderTokenValue, string $productVariantCode, int $quantity)",
            constructor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("orderTokenValue", args[0].clone())?;
    this.set("productVariantCode", args[1].clone())?;
    this.set("quantity", args[2].clone())?;
    Ok(Value::Null)
}
