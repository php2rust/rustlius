//! `SendResetPasswordEmailHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CommandHandler/Admin/Account/SendResetPasswordEmailHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\CommandHandler\Admin\Account\SendResetPasswordEmailHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Bundle\CoreBundle\Command\Admin\Account\SendResetPasswordEmail",
            r"Sylius\Bundle\CoreBundle\Mailer\ResetPasswordEmailManagerInterface",
            r"Sylius\Component\User\Repository\UserRepositoryInterface",
        ])
        .property("private UserRepositoryInterface $userRepository")
        .property("private ResetPasswordEmailManagerInterface $resetPasswordEmailManager")
        .method(
            "__construct(\
                 UserRepositoryInterface $userRepository, ResetPasswordEmailManagerInterface \
                 $resetPasswordEmailManager)",
            constructor,
        )
        .method(
            "__invoke(SendResetPasswordEmail $sendResetPasswordEmail): void",
            invoke,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("userRepository", args[0].clone())?;
    this.set("resetPasswordEmailManager", args[1].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let send_reset_password_email = &args[0];
    let admin_user = this.get("userRepository")?.call(
        "findOneByEmail",
        &[&send_reset_password_email.get("email")?],
    )?;
    assert::not_null(&[&admin_user])?;
    this.get("resetPasswordEmailManager")?.call(
        "sendAdminResetPasswordEmail",
        &[&admin_user, &send_reset_password_email.get("localeCode")?],
    )?;
    Ok(Value::Null)
}
