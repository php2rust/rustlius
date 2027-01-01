//! `ResendVerificationEmailHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CommandHandler/Account/ResendVerificationEmailHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\CommandHandler\Account\ResendVerificationEmailHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Doctrine\Persistence\ObjectManager",
            r"Sylius\Bundle\CoreBundle\Command\Account\ResendVerificationEmail",
            r"Sylius\Component\Channel\Repository\ChannelRepositoryInterface",
            r"Sylius\Component\Mailer\Sender\SenderInterface",
            r"Sylius\Component\User\Repository\UserRepositoryInterface",
            r"Sylius\Component\User\Security\Generator\GeneratorInterface",
        ])
        .property("private UserRepositoryInterface $shopUserRepository")
        .property("private ChannelRepositoryInterface $channelRepository")
        .property("private GeneratorInterface $tokenGenerator")
        .property("private SenderInterface $emailSender")
        .property("private ObjectManager $shopUserManager")
        .method(
            "__construct(\
                 UserRepositoryInterface $shopUserRepository, ChannelRepositoryInterface \
                 $channelRepository, GeneratorInterface $tokenGenerator, SenderInterface \
                 $emailSender, ObjectManager $shopUserManager)",
            constructor,
        )
        .method("__invoke(ResendVerificationEmail $command): void", invoke)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("shopUserRepository", args[0].clone())?;
    this.set("channelRepository", args[1].clone())?;
    this.set("tokenGenerator", args[2].clone())?;
    this.set("emailSender", args[3].clone())?;
    this.set("shopUserManager", args[4].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let command = &args[0];
    let user = this
        .get("shopUserRepository")?
        .call("findOneByEmail", &[&command.get("email")?])?;
    if user.is_null()
        || user.call("isVerified", &[])?.is_truthy()
        || same(&Value::from(false), &user.call("isEnabled", &[])?)
    {
        return Ok(Value::Null);
    }
    let channel = this
        .get("channelRepository")?
        .call("findOneByCode", &[&command.get("channelCode")?])?;
    if channel.is_null()
        || same(
            &Value::from(false),
            &channel.call("isAccountVerificationRequired", &[])?,
        )
    {
        return Ok(Value::Null);
    }
    user.call(
        "setEmailVerificationToken",
        &[&this.get("tokenGenerator")?.call("generate", &[])?],
    )?;
    this.get("shopUserManager")?.call("flush", &[])?;
    this.get("emailSender")?.call("send", &[&if command.get("sendVerificationLink")?.is_truthy() { "verification_token".into() } else { "account_verification".into() }, &Value::from(php_array![user.call("getEmail", &[])?]), &Value::from(php_array!["user" => user.clone(), "channel" => channel.clone(), "localeCode" => command.get("localeCode")?])])?;
    Ok(Value::Null)
}
