//! `ResetPasswordDispatcher`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CommandDispatcher/ResetPasswordDispatcher.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\CommandDispatcher\ResetPasswordDispatcher";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\CoreBundle\CommandDispatcher\ResetPasswordDispatcherInterface",
        ])
        .import(&[r"Symfony\Component\Messenger\MessageBusInterface"])
        .property("private MessageBusInterface $messageBus")
        .method("__construct(MessageBusInterface $messageBus)", constructor)
        .method("dispatch(string $token, string $password): void", dispatch)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("messageBus", args[0].clone())?;
    Ok(Value::Null)
}

/// `dispatch()`.
fn dispatch(this: &Value, args: &[Value]) -> Outcome {
    let token = &args[0];
    let password = &args[1];
    this.get("messageBus")?.call(
        "dispatch",
        &[&construct(
            r"Sylius\Bundle\CoreBundle\Command\Admin\Account\ResetPassword",
            &[token, password],
        )?],
    )?;
    Ok(Value::Null)
}
