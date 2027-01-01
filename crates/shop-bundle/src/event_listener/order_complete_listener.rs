//! `OrderCompleteListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/EventListener/OrderCompleteListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\EventListener\OrderCompleteListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Bundle\CoreBundle\Mailer\OrderEmailManagerInterface",
            r"Symfony\Component\EventDispatcher\GenericEvent",
        ])
        .property("private OrderEmailManagerInterface $orderEmailManager")
        .method(
            "__construct(OrderEmailManagerInterface $orderEmailManager)",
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
    this.set("orderEmailManager", args[0].clone())?;
    Ok(Value::Null)
}

/// `sendConfirmationEmail()`.
fn send_confirmation_email(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let order = event.call("getSubject", &[])?;
    assert::is_instance_of(&[
        &order,
        &Value::from(r"Sylius\Component\Core\Model\OrderInterface"),
    ])?;
    this.get("orderEmailManager")?
        .call("sendConfirmationEmail", &[&order])?;
    Ok(Value::Null)
}
