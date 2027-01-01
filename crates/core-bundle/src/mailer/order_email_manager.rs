//! `OrderEmailManager`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Mailer/OrderEmailManager.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Mailer\OrderEmailManager";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\CoreBundle\Mailer\OrderEmailManagerInterface"])
        .import(&[
            r"Sylius\Component\Core\Model\OrderInterface",
            r"Sylius\Component\Mailer\Sender\SenderInterface",
        ])
        .property("private SenderInterface $emailSender")
        .method("__construct(SenderInterface $emailSender)", constructor)
        .method(
            "sendConfirmationEmail(OrderInterface $order): void",
            send_confirmation_email,
        )
        .method(
            "resendConfirmationEmail(OrderInterface $order): void",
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
    let order = &args[0];
    let customer = order.call("getCustomer", &[])?;
    let email = customer.call("getEmail", &[])?;
    assert::not_null(&[&email])?;
    this.get("emailSender")?.call("send", &[&Value::from("order_confirmation"), &Value::from(php_array![email.clone()]), &Value::from(php_array!["order" => order.clone(), "channel" => order.call("getChannel", &[])?, "localeCode" => order.call("getLocaleCode", &[])?])])?;
    Ok(Value::Null)
}

/// `resendConfirmationEmail()`.
fn resend_confirmation_email(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    let email = order.call("getCustomer", &[])?.call("getEmail", &[])?;
    assert::not_null(&[&email])?;
    this.get("emailSender")?.call("send", &[&Value::from("order_confirmation_resent"), &Value::from(php_array![email.clone()]), &Value::from(php_array!["order" => order.clone(), "channel" => order.call("getChannel", &[])?, "localeCode" => order.call("getLocaleCode", &[])?])])?;
    Ok(Value::Null)
}
