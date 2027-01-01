//! `ProductEventListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/EventListener/ProductEventListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\CatalogPromotion\EventListener\ProductEventListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Symfony\Component\EventDispatcher\GenericEvent",
            r"Symfony\Component\Messenger\MessageBusInterface",
        ])
        .property("private MessageBusInterface $eventBus")
        .method("__construct(MessageBusInterface $eventBus)", constructor)
        .method(
            "dispatchProductCreatedEvent(GenericEvent $event): void",
            dispatch_product_created_event,
        )
        .method(
            "dispatchProductUpdatedEvent(GenericEvent $event): void",
            dispatch_product_updated_event,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("eventBus", args[0].clone())?;
    Ok(Value::Null)
}

/// `dispatchProductCreatedEvent()`.
fn dispatch_product_created_event(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let product = event.call("getSubject", &[])?;
    assert::is_instance_of(&[
        &product,
        &Value::from(r"Sylius\Component\Core\Model\ProductInterface"),
    ])?;
    this.get("eventBus")?.call(
        "dispatch",
        &[&construct(
            r"Sylius\Component\Core\Event\ProductCreated",
            &[&product.call("getCode", &[])?],
        )?],
    )?;
    Ok(Value::Null)
}

/// `dispatchProductUpdatedEvent()`.
fn dispatch_product_updated_event(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let product = event.call("getSubject", &[])?;
    assert::is_instance_of(&[
        &product,
        &Value::from(r"Sylius\Component\Core\Model\ProductInterface"),
    ])?;
    this.get("eventBus")?.call(
        "dispatch",
        &[&construct(
            r"Sylius\Component\Core\Event\ProductUpdated",
            &[&product.call("getCode", &[])?],
        )?],
    )?;
    Ok(Value::Null)
}
