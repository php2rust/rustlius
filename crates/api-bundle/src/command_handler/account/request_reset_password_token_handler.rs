//! `RequestResetPasswordTokenHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/CommandHandler/Account/RequestResetPasswordTokenHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ApiBundle\CommandHandler\Account\RequestResetPasswordTokenHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Bundle\ApiBundle\Command\Account\RequestResetPasswordToken",
            r"Sylius\Component\User\Repository\UserRepositoryInterface",
            r"Sylius\Component\User\Security\Generator\GeneratorInterface",
            r"Symfony\Component\Clock\ClockInterface",
            r"Symfony\Component\Messenger\MessageBusInterface",
        ])
        .property("private UserRepositoryInterface $userRepository")
        .property("private MessageBusInterface $commandBus")
        .property("private GeneratorInterface $generator")
        .property("private ClockInterface $clock")
        .method(
            "__construct(\
                 UserRepositoryInterface $userRepository, MessageBusInterface $commandBus, \
                 GeneratorInterface $generator, ClockInterface $clock)",
            constructor,
        )
        .method("__invoke(RequestResetPasswordToken $command): void", invoke)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("userRepository", args[0].clone())?;
    this.set("commandBus", args[1].clone())?;
    this.set("generator", args[2].clone())?;
    this.set("clock", args[3].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let command = &args[0];
    let user = this
        .get("userRepository")?
        .call("findOneByEmail", &[&command.get("email")?])?;
    if user.is_null() {
        return Ok(Value::Null);
    }
    user.call(
        "setPasswordResetToken",
        &[&this.get("generator")?.call("generate", &[])?],
    )?;
    user.call(
        "setPasswordRequestedAt",
        &[&call_static(
            "DateTime",
            "createFromImmutable",
            &[&this.get("clock")?.call("now", &[])?],
        )?],
    )?;
    this.get("commandBus")?.call(
        "dispatch",
        &[
            &construct(
                r"Sylius\Bundle\ApiBundle\Command\Account\SendResetPasswordEmail",
                &[
                    &command.get("email")?,
                    &command.get("channelCode")?,
                    &command.get("localeCode")?,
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
