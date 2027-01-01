//! `ReviewCreateListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/EventListener/ReviewCreateListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\EventListener\ReviewCreateListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Component\Customer\Context\CustomerContextInterface",
            r"Symfony\Component\EventDispatcher\GenericEvent",
        ])
        .property("private CustomerContextInterface $customerContext")
        .method(
            "__construct(CustomerContextInterface $customerContext)",
            constructor,
        )
        .method(
            "ensureReviewHasAuthor(GenericEvent $event): void",
            ensure_review_has_author,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("customerContext", args[0].clone())?;
    Ok(Value::Null)
}

/// `ensureReviewHasAuthor()`.
fn ensure_review_has_author(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let subject = event.call("getSubject", &[])?;
    assert::is_instance_of(&[
        &subject,
        &Value::from(r"Sylius\Component\Review\Model\ReviewInterface"),
    ])?;
    if !subject.call("getAuthor", &[])?.is_null() {
        return Ok(Value::Null);
    }
    let customer = this.get("customerContext")?.call("getCustomer", &[])?;
    assert::is_instance_of(&[
        &customer,
        &Value::from(r"Sylius\Component\Core\Model\CustomerInterface"),
    ])?;
    subject.call("setAuthor", &[&customer])?;
    Ok(Value::Null)
}
