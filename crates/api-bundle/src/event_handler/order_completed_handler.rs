//! `OrderCompletedHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/EventHandler/OrderCompletedHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\EventHandler\OrderCompletedHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Bundle\ApiBundle\Event\OrderCompleted",
            r"Symfony\Component\Messenger\MessageBusInterface",
        ])
        .property("private MessageBusInterface $commandBus")
        .method("__construct(MessageBusInterface $commandBus)", constructor)
        .method("__invoke(OrderCompleted $orderCompleted): void", invoke)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("commandBus", args[0].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let order_completed = &args[0];
    this.get("commandBus")?.call(
        "dispatch",
        &[&construct(
            r"Sylius\Bundle\ApiBundle\Command\Checkout\SendOrderConfirmation",
            &[&order_completed.call("orderToken", &[])?],
        )?],
    )?;
    Ok(Value::Null)
}
