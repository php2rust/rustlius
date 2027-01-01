//! `RequestShopUserVerification`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Command/Account/RequestShopUserVerification.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Command\Account\RequestShopUserVerification";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ApiBundle\Command\IriToIdentifierConversionAwareInterface"])
        .property("readonly mixed $shopUserId")
        .property("readonly string $channelCode")
        .property("readonly string $localeCode")
        .method(
            "__construct(mixed $shopUserId, string $channelCode, string $localeCode)",
            constructor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("shopUserId", args[0].clone())?;
    this.set("channelCode", args[1].clone())?;
    this.set("localeCode", args[2].clone())?;
    Ok(Value::Null)
}
