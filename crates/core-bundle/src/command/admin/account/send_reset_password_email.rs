//! `SendResetPasswordEmail`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Command/Admin/Account/SendResetPasswordEmail.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Command\Admin\Account\SendResetPasswordEmail";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("string $email")
        .property("string $localeCode")
        .method(
            "__construct(string $email, string $localeCode)",
            constructor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("email", args[0].clone())?;
    this.set("localeCode", args[1].clone())?;
    Ok(Value::Null)
}
