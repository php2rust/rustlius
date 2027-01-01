//! `ProcessOrderListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/EventListener/Workflow/Payment/ProcessOrderListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\EventListener\Workflow\Payment\ProcessOrderListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Component\Order\Processor\OrderProcessorInterface",
            r"Symfony\Component\Workflow\Event\CompletedEvent",
        ])
        .property("private OrderProcessorInterface $orderProcessor")
        .method(
            "__construct(OrderProcessorInterface $orderProcessor)",
            constructor,
        )
        .method("__invoke(CompletedEvent $event): void", invoke)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("orderProcessor", args[0].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let payment = event.call("getSubject", &[])?;
    assert::is_instance_of(&[
        &payment,
        &Value::from(r"Sylius\Component\Core\Model\PaymentInterface"),
    ])?;
    let order = payment.call("getOrder", &[])?;
    assert::is_instance_of(&[
        &order,
        &Value::from(r"Sylius\Component\Core\Model\OrderInterface"),
    ])?;
    this.get("orderProcessor")?.call("process", &[&order])?;
    Ok(Value::Null)
}
