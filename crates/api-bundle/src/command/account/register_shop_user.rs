//! `RegisterShopUser`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Command/Account/RegisterShopUser.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Command\Account\RegisterShopUser";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("readonly string $channelCode")
        .property("readonly string $localeCode")
        .property("readonly string $firstName")
        .property("readonly string $lastName")
        .property("readonly string $email")
        .property("readonly string $password")
        .property("readonly bool $subscribedToNewsletter")
        .method(
            "__construct(\
                 string $channelCode, string $localeCode, string $firstName, string $lastName, \
                 string $email, string $password, bool $subscribedToNewsletter = false)",
            constructor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("channelCode", args[0].clone())?;
    this.set("localeCode", args[1].clone())?;
    this.set("firstName", args[2].clone())?;
    this.set("lastName", args[3].clone())?;
    this.set("email", args[4].clone())?;
    this.set("password", args[5].clone())?;
    this.set("subscribedToNewsletter", args[6].clone())?;
    Ok(Value::Null)
}
