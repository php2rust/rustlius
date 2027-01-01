//! `ResetPasswordHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CommandHandler/Admin/Account/ResetPasswordHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\CommandHandler\Admin\Account\ResetPasswordHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Bundle\CoreBundle\Command\Admin\Account\ResetPassword",
            r"Sylius\Bundle\CoreBundle\Security\UserPasswordResetterInterface",
        ])
        .property("private UserPasswordResetterInterface $userPasswordResetter")
        .method(
            "__construct(UserPasswordResetterInterface $userPasswordResetter)",
            constructor,
        )
        .method("__invoke(ResetPassword $command): void", invoke)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("userPasswordResetter", args[0].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let command = &args[0];
    this.get("userPasswordResetter")?.call(
        "reset",
        &[&command.get("token")?, &command.get("newPassword")?],
    )?;
    Ok(Value::Null)
}
