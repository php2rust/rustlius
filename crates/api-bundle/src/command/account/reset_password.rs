//! `ResetPassword`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Command/Account/ResetPassword.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Command\Account\ResetPassword";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("readonly string $token")
        .property("readonly string $newPassword")
        .property("readonly string $confirmNewPassword")
        .method(
            "__construct(string $token, string $newPassword, string $confirmNewPassword)",
            constructor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("token", args[0].clone())?;
    this.set("newPassword", args[1].clone())?;
    this.set("confirmNewPassword", args[2].clone())?;
    Ok(Value::Null)
}
