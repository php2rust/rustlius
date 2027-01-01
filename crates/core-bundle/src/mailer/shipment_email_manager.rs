//! `ShipmentEmailManager`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Mailer/ShipmentEmailManager.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Mailer\ShipmentEmailManager";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\CoreBundle\Mailer\ShipmentEmailManagerInterface"])
        .import(&[
            r"Sylius\Component\Core\Model\ShipmentInterface",
            r"Sylius\Component\Mailer\Sender\SenderInterface",
        ])
        .property("private SenderInterface $emailSender")
        .method("__construct(SenderInterface $emailSender)", constructor)
        .method(
            "sendConfirmationEmail(ShipmentInterface $shipment): void",
            send_confirmation_email,
        )
        .method(
            "resendConfirmationEmail(ShipmentInterface $shipment): void",
            resend_confirmation_email,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("emailSender", args[0].clone())?;
    Ok(Value::Null)
}

/// `sendConfirmationEmail()`.
fn send_confirmation_email(this: &Value, args: &[Value]) -> Outcome {
    let shipment = &args[0];
    let order = shipment.call("getOrder", &[])?;
    let email = order.call("getCustomer", &[])?.call("getEmail", &[])?;
    assert::not_null(&[&email])?;
    this.get("emailSender")?.call("send", &[&Value::from("shipment_confirmation"), &Value::from(php_array![email.clone()]), &Value::from(php_array!["shipment" => shipment.clone(), "order" => order.clone(), "channel" => order.call("getChannel", &[])?, "localeCode" => order.call("getLocaleCode", &[])?])])?;
    Ok(Value::Null)
}

/// `resendConfirmationEmail()`.
fn resend_confirmation_email(this: &Value, args: &[Value]) -> Outcome {
    let shipment = &args[0];
    let order = shipment.call("getOrder", &[])?;
    assert::not_null(&[&order])?;
    let email = order.call("getCustomer", &[])?.call("getEmail", &[])?;
    assert::not_null(&[&email])?;
    this.get("emailSender")?.call("send", &[&Value::from("shipment_confirmation_resent"), &Value::from(php_array![email.clone()]), &Value::from(php_array!["shipment" => shipment.clone(), "order" => order.clone(), "channel" => order.call("getChannel", &[])?, "localeCode" => order.call("getLocaleCode", &[])?])])?;
    Ok(Value::Null)
}
