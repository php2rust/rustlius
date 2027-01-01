//! `SendAccountRegistrationEmailHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/CommandHandler/Account/SendAccountRegistrationEmailHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ApiBundle\CommandHandler\Account\SendAccountRegistrationEmailHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Bundle\ApiBundle\Command\Account\SendAccountRegistrationEmail",
            r"Sylius\Bundle\CoreBundle\Mailer\AccountRegistrationEmailManagerInterface",
            r"Sylius\Component\Channel\Repository\ChannelRepositoryInterface",
            r"Sylius\Component\User\Repository\UserRepositoryInterface",
        ])
        .property("private UserRepositoryInterface $shopUserRepository")
        .property("private ChannelRepositoryInterface $channelRepository")
        .property(
            "private AccountRegistrationEmailManagerInterface $accountRegistrationEmailManager",
        )
        .method(
            "__construct(\
                 UserRepositoryInterface $shopUserRepository, ChannelRepositoryInterface \
                 $channelRepository, AccountRegistrationEmailManagerInterface \
                 $accountRegistrationEmailManager)",
            constructor,
        )
        .method(
            "__invoke(SendAccountRegistrationEmail $command): void",
            invoke,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("shopUserRepository", args[0].clone())?;
    this.set("channelRepository", args[1].clone())?;
    this.set("accountRegistrationEmailManager", args[2].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let command = &args[0];
    let shop_user = this
        .get("shopUserRepository")?
        .call("findOneByEmail", &[&command.get("shopUserEmail")?])?;
    let channel = this
        .get("channelRepository")?
        .call("findOneByCode", &[&command.get("channelCode")?])?;
    if channel
        .call("isAccountVerificationRequired", &[])?
        .is_truthy()
        && !shop_user.call("isEnabled", &[])?.is_truthy()
    {
        return Ok(Value::Null);
    }
    this.get("accountRegistrationEmailManager")?.call(
        "sendAccountRegistrationEmail",
        &[&shop_user, &channel, &command.get("localeCode")?],
    )?;
    Ok(Value::Null)
}
