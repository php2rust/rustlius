//! `ProductVariantEventSubscriber`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/EventSubscriber/ProductVariantEventSubscriber.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\EventSubscriber\ProductVariantEventSubscriber";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Component\EventDispatcher\EventSubscriberInterface"])
        .import(&[
            r"Symfony\Component\HttpKernel\Event\ViewEvent",
            r"Symfony\Component\Messenger\MessageBusInterface",
        ])
        .property("private MessageBusInterface $eventBus")
        .method("__construct(MessageBusInterface $eventBus)", constructor)
        .method("static getSubscribedEvents(): array", get_subscribed_events)
        .method("postWrite(ViewEvent $event): void", post_write)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("eventBus", args[0].clone())?;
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
    let variant = event.call("getControllerResult", &[])?;
    let method = event.call("getRequest", &[])?.call("getMethod", &[])?;
    if !variant.is_a(r"Sylius\Component\Core\Model\ProductVariantInterface") {
        return Ok(Value::Null);
    }
    if same(&method, &Value::from("POST")) {
        this.get("eventBus")?.call(
            "dispatch",
            &[&construct(
                r"Sylius\Component\Core\Event\ProductVariantCreated",
                &[&variant.call("getCode", &[])?],
            )?],
        )?;
        return Ok(Value::Null);
    }
    if same(&method, &Value::from("PUT")) {
        this.get("eventBus")?.call(
            "dispatch",
            &[&construct(
                r"Sylius\Component\Core\Event\ProductVariantUpdated",
                &[&variant.call("getCode", &[])?],
            )?],
        )?;
    }
    Ok(Value::Null)
}
