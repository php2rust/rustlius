//! `RequestResetPasswordEmail`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Command/Admin/Account/RequestResetPasswordEmail.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Command\Admin\Account\RequestResetPasswordEmail";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("string $email")
        .method("__construct(string $email)", constructor)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("email", args[0].clone())?;
    Ok(Value::Null)
}
