//! `RequestResetPasswordEmailHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CommandHandler/Admin/Account/RequestResetPasswordEmailHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\CommandHandler\Admin\Account\RequestResetPasswordEmailHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Bundle\CoreBundle\Command\Admin\Account\RequestResetPasswordEmail",
            r"Sylius\Component\User\Repository\UserRepositoryInterface",
            r"Sylius\Component\User\Security\Generator\GeneratorInterface",
            r"Symfony\Component\Clock\ClockInterface",
            r"Symfony\Component\Messenger\MessageBusInterface",
        ])
        .property("private UserRepositoryInterface $userRepository")
        .property("private GeneratorInterface $generator")
        .property("private ClockInterface $clock")
        .property("private MessageBusInterface $commandBus")
        .method(
            "__construct(\
                 UserRepositoryInterface $userRepository, GeneratorInterface $generator, \
                 ClockInterface $clock, MessageBusInterface $commandBus)",
            constructor,
        )
        .method(
            "__invoke(RequestResetPasswordEmail $requestResetPasswordEmail): void",
            invoke,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("userRepository", args[0].clone())?;
    this.set("generator", args[1].clone())?;
    this.set("clock", args[2].clone())?;
    this.set("commandBus", args[3].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let request_reset_password_email = &args[0];
    let admin_user = this.get("userRepository")?.call(
        "findOneByEmail",
        &[&request_reset_password_email.get("email")?],
    )?;
    if admin_user.is_null() {
        return Ok(Value::Null);
    }
    admin_user.call(
        "setPasswordResetToken",
        &[&this.get("generator")?.call("generate", &[])?],
    )?;
    admin_user.call(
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
                r"Sylius\Bundle\CoreBundle\Command\Admin\Account\SendResetPasswordEmail",
                &[
                    &admin_user.call("getEmail", &[])?,
                    &admin_user.call("getLocaleCode", &[])?,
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
