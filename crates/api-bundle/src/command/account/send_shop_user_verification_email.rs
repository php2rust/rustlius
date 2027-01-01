//! `SendShopUserVerificationEmail`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Command/Account/SendShopUserVerificationEmail.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Command\Account\SendShopUserVerificationEmail";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("readonly string $shopUserEmail")
        .property("readonly string $localeCode")
        .property("readonly string $channelCode")
        .method(
            "__construct(string $shopUserEmail, string $localeCode, string $channelCode)",
            constructor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("shopUserEmail", args[0].clone())?;
    this.set("localeCode", args[1].clone())?;
    this.set("channelCode", args[2].clone())?;
    Ok(Value::Null)
}
