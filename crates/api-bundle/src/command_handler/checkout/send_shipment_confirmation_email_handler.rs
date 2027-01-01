//! `SendShipmentConfirmationEmailHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/CommandHandler/Checkout/SendShipmentConfirmationEmailHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ApiBundle\CommandHandler\Checkout\SendShipmentConfirmationEmailHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Bundle\ApiBundle\Command\Checkout\SendShipmentConfirmationEmail",
            r"Sylius\Bundle\CoreBundle\Mailer\ShipmentEmailManagerInterface",
            r"Sylius\Component\Core\Repository\ShipmentRepositoryInterface",
        ])
        .property("private ShipmentRepositoryInterface $shipmentRepository")
        .property("private ShipmentEmailManagerInterface $shipmentEmailManager")
        .method(
            "__construct(\
                 ShipmentRepositoryInterface $shipmentRepository, ShipmentEmailManagerInterface \
                 $shipmentEmailManager)",
            constructor,
        )
        .method(
            "__invoke(SendShipmentConfirmationEmail $sendShipmentConfirmationEmail): void",
            invoke,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("shipmentRepository", args[0].clone())?;
    this.set("shipmentEmailManager", args[1].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let send_shipment_confirmation_email = &args[0];
    let shipment = this.get("shipmentRepository")?.call(
        "find",
        &[&send_shipment_confirmation_email.get("shipmentId")?],
    )?;
    let order = shipment.call("getOrder", &[])?;
    assert::not_null(&[&order])?;
    let email = order.call("getCustomer", &[])?.call("getEmail", &[])?;
    assert::not_null(&[&email])?;
    this.get("shipmentEmailManager")?
        .call("sendConfirmationEmail", &[&shipment])?;
    Ok(Value::Null)
}
