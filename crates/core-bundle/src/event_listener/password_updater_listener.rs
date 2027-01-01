//! `PasswordUpdaterListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/EventListener/PasswordUpdaterListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\EventListener\PasswordUpdaterListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\UserBundle\EventListener\PasswordUpdaterListener")
        .import(&[r"Symfony\Component\EventDispatcher\GenericEvent"])
        .method(
            "customerUpdateEvent(GenericEvent $event): void",
            customer_update_event,
        )
        .register();
}

/// `customerUpdateEvent()`.
fn customer_update_event(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let customer = event.call("getSubject", &[])?;
    assert::is_instance_of(&[
        &customer,
        &Value::from(r"Sylius\Component\Core\Model\CustomerInterface"),
    ])?;
    let user = customer.call("getUser", &[])?;
    if !user.is_null() {
        this.call("updatePassword", &[&user])?;
    }
    Ok(Value::Null)
}
