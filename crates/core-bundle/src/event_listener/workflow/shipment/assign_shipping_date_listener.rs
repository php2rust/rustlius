//! `AssignShippingDateListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/EventListener/Workflow/Shipment/AssignShippingDateListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\EventListener\Workflow\Shipment\AssignShippingDateListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Bundle\ShippingBundle\Assigner\ShippingDateAssignerInterface",
            r"Symfony\Component\Workflow\Event\TransitionEvent",
        ])
        .property("private ShippingDateAssignerInterface $shippingDateAssigner")
        .method(
            "__construct(ShippingDateAssignerInterface $shippingDateAssigner)",
            constructor,
        )
        .method("__invoke(TransitionEvent $event): void", invoke)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("shippingDateAssigner", args[0].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let shipment = event.call("getSubject", &[])?;
    assert::is_instance_of(&[
        &shipment,
        &Value::from(r"Sylius\Component\Core\Model\ShipmentInterface"),
    ])?;
    this.get("shippingDateAssigner")?
        .call("assign", &[&shipment])?;
    Ok(Value::Null)
}
