//! `SendShopUserVerificationEmailHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/CommandHandler/Account/SendShopUserVerificationEmailHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ApiBundle\CommandHandler\Account\SendShopUserVerificationEmailHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Bundle\ApiBundle\Command\Account\SendShopUserVerificationEmail",
            r"Sylius\Bundle\CoreBundle\Mailer\AccountVerificationEmailManagerInterface",
            r"Sylius\Component\Channel\Repository\ChannelRepositoryInterface",
            r"Sylius\Component\User\Repository\UserRepositoryInterface",
        ])
        .property("private UserRepositoryInterface $shopUserRepository")
        .property("private ChannelRepositoryInterface $channelRepository")
        .property(
            "private AccountVerificationEmailManagerInterface $accountVerificationEmailManager",
        )
        .method(
            "__construct(\
                 UserRepositoryInterface $shopUserRepository, ChannelRepositoryInterface \
                 $channelRepository, AccountVerificationEmailManagerInterface \
                 $accountVerificationEmailManager)",
            constructor,
        )
        .method(
            "__invoke(SendShopUserVerificationEmail $command): void",
            invoke,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("shopUserRepository", args[0].clone())?;
    this.set("channelRepository", args[1].clone())?;
    this.set("accountVerificationEmailManager", args[2].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let command = &args[0];
    let shop_user = this
        .get("shopUserRepository")?
        .call("findOneByEmail", &[&command.get("shopUserEmail")?])?;
    if shop_user.is_null() {
        return Err(php::exception(
            r"Sylius\Bundle\ApiBundle\Exception\UserNotFoundException",
            &[&php::sprintf(&[
                &Value::from("User with email %s has not been found."),
                &command.get("shopUserEmail")?,
            ])?],
        )?);
    }
    let channel = this
        .get("channelRepository")?
        .call("findOneByCode", &[&command.get("channelCode")?])?;
    if channel.is_null() {
        return Err(php::exception(
            r"Sylius\Bundle\ApiBundle\Exception\ChannelNotFoundException",
            &[&php::sprintf(&[
                &Value::from("Channel with code %s has not been found."),
                &command.get("channelCode")?,
            ])?],
        )?);
    }
    this.get("accountVerificationEmailManager")?.call(
        "sendAccountVerificationEmail",
        &[&shop_user, &channel, &command.get("localeCode")?],
    )?;
    Ok(Value::Null)
}
