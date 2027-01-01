//! `PickupCart`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Command/Cart/PickupCart.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Command\Cart\PickupCart";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("readonly string $channelCode")
        .property("readonly string $localeCode")
        .property("readonly ?string $email")
        .property("readonly ?string $tokenValue")
        .method(
            "__construct(\
                 string $channelCode, string $localeCode, ?string $email = null, ?string \
                 $tokenValue = null)",
            constructor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("channelCode", args[0].clone())?;
    this.set("localeCode", args[1].clone())?;
    this.set("email", args[2].clone())?;
    this.set("tokenValue", args[3].clone())?;
    Ok(Value::Null)
}
