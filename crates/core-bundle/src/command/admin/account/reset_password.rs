//! `ResetPassword`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Command/Admin/Account/ResetPassword.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Command\Admin\Account\ResetPassword";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("readonly string $token")
        .property("readonly string $newPassword")
        .property("readonly ?string $confirmNewPassword")
        .method(
            "__construct(string $token, string $newPassword, ?string $confirmNewPassword = null)",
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
