//! `ResendShipmentConfirmationEmailHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CommandHandler/ResendShipmentConfirmationEmailHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\CommandHandler\ResendShipmentConfirmationEmailHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Bundle\CoreBundle\Command\ResendShipmentConfirmationEmail",
            r"Sylius\Bundle\CoreBundle\Mailer\ShipmentEmailManagerInterface",
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
        ])
        .property("private RepositoryInterface $shipmentRepository")
        .property("private ShipmentEmailManagerInterface $shipmentEmailManager")
        .method(
            "__construct(\
                 RepositoryInterface $shipmentRepository, ShipmentEmailManagerInterface \
                 $shipmentEmailManager)",
            constructor,
        )
        .method(
            "__invoke(ResendShipmentConfirmationEmail $resendShipmentConfirmationEmail): void",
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
    let resend_shipment_confirmation_email = &args[0];
    let shipment = this.get("shipmentRepository")?.call(
        "find",
        &[&resend_shipment_confirmation_email.get("shipmentId")?],
    )?;
    if shipment.is_null() {
        return Err(php::exception(
            r"Symfony\Component\HttpKernel\Exception\NotFoundHttpException",
            &[&php::sprintf(&[
                &Value::from("Shipment with id \"%s\" does not exist."),
                &resend_shipment_confirmation_email.get("shipmentId")?,
            ])?],
        )?);
    }
    this.get("shipmentEmailManager")?
        .call("resendConfirmationEmail", &[&shipment])?;
    Ok(Value::Null)
}
