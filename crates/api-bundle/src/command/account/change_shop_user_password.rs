//! `ChangeShopUserPassword`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Command/Account/ChangeShopUserPassword.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Command\Account\ChangeShopUserPassword";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("readonly string $newPassword")
        .property("readonly string $confirmNewPassword")
        .property("readonly string $currentPassword")
        .property("readonly mixed $shopUserId")
        .method(
            "__construct(\
                 string $newPassword, string $confirmNewPassword, string $currentPassword, \
                 mixed $shopUserId)",
            constructor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("newPassword", args[0].clone())?;
    this.set("confirmNewPassword", args[1].clone())?;
    this.set("currentPassword", args[2].clone())?;
    this.set("shopUserId", args[3].clone())?;
    Ok(Value::Null)
}
