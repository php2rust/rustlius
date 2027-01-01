//! `RequestResetPasswordToken`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Command/Account/RequestResetPasswordToken.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Command\Account\RequestResetPasswordToken";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ApiBundle\Command\IriToIdentifierConversionAwareInterface"])
        .property("readonly string $channelCode")
        .property("readonly string $localeCode")
        .property("readonly string $email")
        .method(
            "__construct(string $channelCode, string $localeCode, string $email)",
            constructor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("channelCode", args[0].clone())?;
    this.set("localeCode", args[1].clone())?;
    this.set("email", args[2].clone())?;
    Ok(Value::Null)
}
