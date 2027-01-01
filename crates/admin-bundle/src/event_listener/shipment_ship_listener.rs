//! `ShipmentShipListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/EventListener/ShipmentShipListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\EventListener\ShipmentShipListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Bundle\CoreBundle\Mailer\ShipmentEmailManagerInterface",
            r"Symfony\Component\EventDispatcher\GenericEvent",
        ])
        .property("private ShipmentEmailManagerInterface $shipmentEmailManager")
        .method(
            "__construct(ShipmentEmailManagerInterface $shipmentEmailManager)",
            constructor,
        )
        .method(
            "sendConfirmationEmail(GenericEvent $event): void",
            send_confirmation_email,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("shipmentEmailManager", args[0].clone())?;
    Ok(Value::Null)
}

/// `sendConfirmationEmail()`.
fn send_confirmation_email(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let shipment = event.call("getSubject", &[])?;
    assert::is_instance_of(&[
        &shipment,
        &Value::from(r"Sylius\Component\Core\Model\ShipmentInterface"),
    ])?;
    this.get("shipmentEmailManager")?
        .call("sendConfirmationEmail", &[&shipment])?;
    Ok(Value::Null)
}
