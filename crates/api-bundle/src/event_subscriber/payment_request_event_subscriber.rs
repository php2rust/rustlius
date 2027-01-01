//! `PaymentRequestEventSubscriber`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/EventSubscriber/PaymentRequestEventSubscriber.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\EventSubscriber\PaymentRequestEventSubscriber";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Component\EventDispatcher\EventSubscriberInterface"])
        .import(&[
            r"Sylius\Bundle\PaymentBundle\Announcer\PaymentRequestAnnouncerInterface",
            r"Symfony\Component\HttpKernel\Event\ViewEvent",
        ])
        .property("private PaymentRequestAnnouncerInterface $paymentRequestAnnouncer")
        .method(
            "__construct(PaymentRequestAnnouncerInterface $paymentRequestAnnouncer)",
            constructor,
        )
        .method("static getSubscribedEvents(): array", get_subscribed_events)
        .method("postWrite(ViewEvent $event): void", post_write)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("paymentRequestAnnouncer", args[0].clone())?;
    Ok(Value::Null)
}

/// `getSubscribedEvents()`.
fn get_subscribed_events(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(
        php_array!["kernel.view" => Value::from(php_array!["postWrite", 31])],
    ))
}

/// `postWrite()`.
fn post_write(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let payment_request = event.call("getControllerResult", &[])?;
    if !payment_request.is_a(r"Sylius\Component\Payment\Model\PaymentRequestInterface") {
        return Ok(Value::Null);
    }
    if php::in_array(&[
        &event.call("getRequest", &[])?.call("getMethod", &[])?,
        &Value::from(php_array!["POST", "PUT", "PATCH"]),
        &Value::from(true),
    ])?
    .is_truthy()
    {
        this.get("paymentRequestAnnouncer")?
            .call("dispatchPaymentRequestCommand", &[&payment_request])?;
    }
    Ok(Value::Null)
}
