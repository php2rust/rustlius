//! `ResendVerificationEmail`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Command/Account/ResendVerificationEmail.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Command\Account\ResendVerificationEmail";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("string $channelCode")
        .property("string $localeCode")
        .property("string $email")
        .property("bool $sendVerificationLink")
        .method(
            "__construct(\
                 string $channelCode, string $localeCode, string $email, bool \
                 $sendVerificationLink = false)",
            constructor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("channelCode", args[0].clone())?;
    this.set("localeCode", args[1].clone())?;
    this.set("email", args[2].clone())?;
    this.set("sendVerificationLink", args[3].clone())?;
    Ok(Value::Null)
}
