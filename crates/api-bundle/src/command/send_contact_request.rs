//! `SendContactRequest`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Command/SendContactRequest.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Command\SendContactRequest";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("readonly string $channelCode")
        .property("readonly string $localeCode")
        .property("readonly ?string $email")
        .property("readonly ?string $message")
        .method(
            "__construct(\
                 string $channelCode, string $localeCode, ?string $email = null, ?string \
                 $message = null)",
            constructor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("channelCode", args[0].clone())?;
    this.set("localeCode", args[1].clone())?;
    this.set("email", args[2].clone())?;
    this.set("message", args[3].clone())?;
    Ok(Value::Null)
}
