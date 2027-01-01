//! `UpdateCart`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Command/Checkout/UpdateCart.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Command\Checkout\UpdateCart";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[r"Sylius\Component\Addressing\Model\AddressInterface"])
        .property("readonly string $orderTokenValue")
        .property("readonly ?string $email")
        .property("readonly ?AddressInterface $billingAddress")
        .property("readonly ?AddressInterface $shippingAddress")
        .property("readonly ?string $couponCode")
        .method(
            "__construct(\
                 string $orderTokenValue, ?string $email = null, ?AddressInterface \
                 $billingAddress = null, ?AddressInterface $shippingAddress = null, ?string \
                 $couponCode = null)",
            constructor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("orderTokenValue", args[0].clone())?;
    this.set("email", args[1].clone())?;
    this.set("billingAddress", args[2].clone())?;
    this.set("shippingAddress", args[3].clone())?;
    this.set("couponCode", args[4].clone())?;
    Ok(Value::Null)
}
