//! `SellOrderInventoryListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/EventListener/Workflow/OrderPayment/SellOrderInventoryListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\EventListener\Workflow\OrderPayment\SellOrderInventoryListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Component\Core\Inventory\Operator\OrderInventoryOperatorInterface",
            r"Symfony\Component\Workflow\Event\CompletedEvent",
        ])
        .property("private OrderInventoryOperatorInterface $orderInventoryOperator")
        .method(
            "__construct(OrderInventoryOperatorInterface $orderInventoryOperator)",
            constructor,
        )
        .method("__invoke(CompletedEvent $event): void", invoke)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("orderInventoryOperator", args[0].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let order = event.call("getSubject", &[])?;
    assert::is_instance_of(&[
        &order,
        &Value::from(r"Sylius\Component\Core\Model\OrderInterface"),
    ])?;
    this.get("orderInventoryOperator")?
        .call("sell", &[&order])?;
    Ok(Value::Null)
}
