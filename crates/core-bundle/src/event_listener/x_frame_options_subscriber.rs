//! `XFrameOptionsSubscriber`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/EventListener/XFrameOptionsSubscriber.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\EventListener\XFrameOptionsSubscriber";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Component\EventDispatcher\EventSubscriberInterface"])
        .import(&[r"Symfony\Component\HttpKernel\Event\ResponseEvent"])
        .method("static getSubscribedEvents(): array", get_subscribed_events)
        .method(
            "onKernelResponse(ResponseEvent $event): void",
            on_kernel_response,
        )
        .register();
}

/// `getSubscribedEvents()`.
fn get_subscribed_events(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(
        php_array!["kernel.response" => "onKernelResponse"],
    ))
}

/// `onKernelResponse()`.
fn on_kernel_response(_: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    if !event.call("isMainRequest", &[])?.is_truthy() {
        return Ok(Value::Null);
    }
    let response = event.call("getResponse", &[])?;
    response.get("headers")?.call(
        "set",
        &[&Value::from("X-Frame-Options"), &Value::from("sameorigin")],
    )?;
    Ok(Value::Null)
}
