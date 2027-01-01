//! `CancelShipmentListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/EventListener/Workflow/Order/CancelShipmentListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\EventListener\Workflow\Order\CancelShipmentListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Abstraction\StateMachine\StateMachineInterface",
            r"Symfony\Component\Workflow\Event\CompletedEvent",
        ])
        .property("private StateMachineInterface $compositeOrderStateMachine")
        .method(
            "__construct(StateMachineInterface $compositeOrderStateMachine)",
            constructor,
        )
        .method("__invoke(CompletedEvent $event): void", invoke)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("compositeOrderStateMachine", args[0].clone())?;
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
    let shipments = order.call("getShipments", &[])?;
    for (_, shipment) in shipments.pairs()? {
        if this
            .get("compositeOrderStateMachine")?
            .call(
                "can",
                &[
                    &shipment,
                    &Value::from("sylius_shipment"),
                    &Value::from("cancel"),
                ],
            )?
            .is_truthy()
        {
            this.get("compositeOrderStateMachine")?.call(
                "apply",
                &[
                    &shipment,
                    &Value::from("sylius_shipment"),
                    &Value::from("cancel"),
                ],
            )?;
        }
    }
    Ok(Value::Null)
}
