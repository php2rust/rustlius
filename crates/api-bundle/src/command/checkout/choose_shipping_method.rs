//! `ChooseShippingMethod`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Command/Checkout/ChooseShippingMethod.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Command\Checkout\ChooseShippingMethod";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ApiBundle\Command\IriToIdentifierConversionAwareInterface"])
        .property("readonly string $orderTokenValue")
        .property("readonly mixed $shipmentId")
        .property("readonly string $shippingMethodCode")
        .method(
            "__construct(string $orderTokenValue, mixed $shipmentId, string $shippingMethodCode)",
            constructor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("orderTokenValue", args[0].clone())?;
    this.set("shipmentId", args[1].clone())?;
    this.set("shippingMethodCode", args[2].clone())?;
    Ok(Value::Null)
}
