//! `SendResetPasswordEmailHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/CommandHandler/Account/SendResetPasswordEmailHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ApiBundle\CommandHandler\Account\SendResetPasswordEmailHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Bundle\ApiBundle\Command\Account\SendResetPasswordEmail",
            r"Sylius\Bundle\CoreBundle\Mailer\ResetPasswordEmailManagerInterface",
            r"Sylius\Component\Channel\Repository\ChannelRepositoryInterface",
            r"Sylius\Component\User\Repository\UserRepositoryInterface",
        ])
        .property("private ChannelRepositoryInterface $channelRepository")
        .property("private UserRepositoryInterface $userRepository")
        .property("private ResetPasswordEmailManagerInterface $resetPasswordEmailManager")
        .method(
            "__construct(\
                 ChannelRepositoryInterface $channelRepository, UserRepositoryInterface \
                 $userRepository, ResetPasswordEmailManagerInterface \
                 $resetPasswordEmailManager)",
            constructor,
        )
        .method("__invoke(SendResetPasswordEmail $command): void", invoke)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("channelRepository", args[0].clone())?;
    this.set("userRepository", args[1].clone())?;
    this.set("resetPasswordEmailManager", args[2].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let command = &args[0];
    let user = this
        .get("userRepository")?
        .call("findOneByEmail", &[&command.get("email")?])?;
    let channel = this
        .get("channelRepository")?
        .call("findOneByCode", &[&command.get("channelCode")?])?;
    this.get("resetPasswordEmailManager")?.call(
        "sendResetPasswordEmail",
        &[&user, &channel, &command.get("localeCode")?],
    )?;
    Ok(Value::Null)
}
