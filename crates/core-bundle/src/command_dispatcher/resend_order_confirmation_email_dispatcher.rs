//! `ResendOrderConfirmationEmailDispatcher`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CommandDispatcher/ResendOrderConfirmationEmailDispatcher.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\CommandDispatcher\ResendOrderConfirmationEmailDispatcher";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Bundle\CoreBundle\CommandDispatcher\ResendOrderConfirmationEmailDispatcherInterface"])
.import(&[r"Sylius\Component\Core\Model\OrderInterface", r"Symfony\Component\Messenger\MessageBusInterface"])
.property("private MessageBusInterface $messageBus")
.method("__construct(MessageBusInterface $messageBus)", constructor)
.method("dispatch(OrderInterface $order): void", dispatch)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("messageBus", args[0].clone())?;
    Ok(Value::Null)
}

/// `dispatch()`.
fn dispatch(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    let order_token_value = order.call("getTokenValue", &[])?;
    if order_token_value.is_null() {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&Value::from("Order token value cannot be null.")],
        )?);
    }
    this.get("messageBus")?.call(
        "dispatch",
        &[&construct(
            r"Sylius\Bundle\CoreBundle\Command\ResendOrderConfirmationEmail",
            &[&order_token_value],
        )?],
    )?;
    Ok(Value::Null)
}
