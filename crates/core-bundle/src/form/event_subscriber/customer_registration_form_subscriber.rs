//! `CustomerRegistrationFormSubscriber`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/EventSubscriber/CustomerRegistrationFormSubscriber.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\Form\EventSubscriber\CustomerRegistrationFormSubscriber";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Component\EventDispatcher\EventSubscriberInterface"])
        .import(&[
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Symfony\Component\Form\FormEvent",
        ])
        .property("private RepositoryInterface $customerRepository")
        .method(
            "__construct(RepositoryInterface $customerRepository)",
            constructor,
        )
        .method("static getSubscribedEvents(): array", get_subscribed_events)
        .method("preSubmit(FormEvent $event): void", pre_submit)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("customerRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `getSubscribedEvents()`.
fn get_subscribed_events(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array!["form.pre_submit" => "preSubmit"]))
}

/// `preSubmit()`.
fn pre_submit(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let raw_data = event.call("getData", &[])?;
    let form = event.call("getForm", &[])?;
    let data = form.call("getData", &[])?;
    if !data.is_a(r"Sylius\Component\Core\Model\CustomerInterface") {
        return Ok(Value::Null);
    }
    if !raw_data.item(&Value::from("email"))?.is_truthy() {
        return Ok(Value::Null);
    }
    let existing_customer = this.get("customerRepository")?.call(
        "findOneBy",
        &[&Value::from(
            php_array!["email" => raw_data.item(&Value::from("email"))?],
        )],
    )?;
    if existing_customer.is_null() || !existing_customer.call("getUser", &[])?.is_null() {
        return Ok(Value::Null);
    }
    existing_customer.call("setUser", &[&data.call("getUser", &[])?])?;
    form.call("setData", &[&existing_customer])?;
    Ok(Value::Null)
}
