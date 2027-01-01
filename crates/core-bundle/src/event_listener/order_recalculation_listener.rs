//! `OrderRecalculationListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/EventListener/OrderRecalculationListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\EventListener\OrderRecalculationListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Component\Order\Processor\OrderProcessorInterface",
            r"Symfony\Component\EventDispatcher\GenericEvent",
        ])
        .property("private OrderProcessorInterface $orderProcessor")
        .method(
            "__construct(OrderProcessorInterface $orderProcessor)",
            constructor,
        )
        .method(
            "recalculateOrder(GenericEvent $event): void",
            recalculate_order,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("orderProcessor", args[0].clone())?;
    Ok(Value::Null)
}

/// `recalculateOrder()`.
fn recalculate_order(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let order = event.call("getSubject", &[])?;
    assert::is_instance_of(&[
        &order,
        &Value::from(r"Sylius\Component\Core\Model\OrderInterface"),
    ])?;
    this.get("orderProcessor")?.call("process", &[&order])?;
    Ok(Value::Null)
}
