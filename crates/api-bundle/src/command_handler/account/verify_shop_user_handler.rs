//! `VerifyShopUserHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/CommandHandler/Account/VerifyShopUserHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\CommandHandler\Account\VerifyShopUserHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Bundle\ApiBundle\Command\Account\VerifyShopUser",
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Symfony\Component\Clock\ClockInterface",
            r"Symfony\Component\Messenger\MessageBusInterface",
        ])
        .property("private RepositoryInterface $shopUserRepository")
        .property("private ClockInterface $clock")
        .property("private MessageBusInterface $commandBus")
        .method(
            "__construct(\
                 RepositoryInterface $shopUserRepository, ClockInterface $clock, \
                 MessageBusInterface $commandBus)",
            constructor,
        )
        .method("__invoke(VerifyShopUser $command): void", invoke)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("shopUserRepository", args[0].clone())?;
    this.set("clock", args[1].clone())?;
    this.set("commandBus", args[2].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let command = &args[0];
    let user = this.get("shopUserRepository")?.call(
        "findOneBy",
        &[&Value::from(
            php_array!["emailVerificationToken" => command.get("token")?],
        )],
    )?;
    if user.is_null() {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from("There is no shop user with %s email verification token"),
                &command.get("token")?,
            ])?],
        )?);
    }
    user.call(
        "setVerifiedAt",
        &[&call_static(
            "DateTime",
            "createFromImmutable",
            &[&this.get("clock")?.call("now", &[])?],
        )?],
    )?;
    user.call("setEmailVerificationToken", &[&Value::Null])?;
    user.call("enable", &[])?;
    this.get("commandBus")?.call(
        "dispatch",
        &[
            &construct(
                r"Sylius\Bundle\ApiBundle\Command\Account\SendAccountRegistrationEmail",
                &[
                    &user.call("getEmail", &[])?,
                    &command.get("localeCode")?,
                    &command.get("channelCode")?,
                ],
            )?,
            &Value::from(php_array![construct(
                r"Symfony\Component\Messenger\Stamp\DispatchAfterCurrentBusStamp",
                &[]
            )?]),
        ],
    )?;
    Ok(Value::Null)
}
