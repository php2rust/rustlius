//! `VerifyShopUser`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Command/Account/VerifyShopUser.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Command\Account\VerifyShopUser";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("readonly string $channelCode")
        .property("readonly string $localeCode")
        .property("readonly string $token")
        .method(
            "__construct(string $channelCode, string $localeCode, string $token)",
            constructor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("channelCode", args[0].clone())?;
    this.set("localeCode", args[1].clone())?;
    this.set("token", args[2].clone())?;
    Ok(Value::Null)
}
