//! `RequestShopUserVerificationHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/CommandHandler/Account/RequestShopUserVerificationHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ApiBundle\CommandHandler\Account\RequestShopUserVerificationHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Bundle\ApiBundle\Command\Account\RequestShopUserVerification",
            r"Sylius\Component\User\Repository\UserRepositoryInterface",
            r"Sylius\Component\User\Security\Generator\GeneratorInterface",
            r"Symfony\Component\Messenger\MessageBusInterface",
        ])
        .property("private UserRepositoryInterface $shopUserRepository")
        .property("private GeneratorInterface $tokenGenerator")
        .property("private MessageBusInterface $commandBus")
        .method(
            "__construct(\
                 UserRepositoryInterface $shopUserRepository, GeneratorInterface \
                 $tokenGenerator, MessageBusInterface $commandBus)",
            constructor,
        )
        .method(
            "__invoke(RequestShopUserVerification $command): void",
            invoke,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("shopUserRepository", args[0].clone())?;
    this.set("tokenGenerator", args[1].clone())?;
    this.set("commandBus", args[2].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let command = &args[0];
    let user = this
        .get("shopUserRepository")?
        .call("find", &[&command.get("shopUserId")?])?;
    assert::not_null(&[&user])?;
    let token = this.get("tokenGenerator")?.call("generate", &[])?;
    user.call("setEmailVerificationToken", &[&token])?;
    let customer = user.call("getCustomer", &[])?;
    this.get("commandBus")?.call(
        "dispatch",
        &[
            &construct(
                r"Sylius\Bundle\ApiBundle\Command\Account\SendShopUserVerificationEmail",
                &[
                    &customer.call("getEmail", &[])?,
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
