//! `ProductVariantEventListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/EventListener/ProductVariantEventListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\CatalogPromotion\EventListener\ProductVariantEventListener";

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
            "dispatchProductVariantCreatedEvent(GenericEvent $event): void",
            dispatch_product_variant_created_event,
        )
        .method(
            "dispatchProductVariantUpdatedEvent(GenericEvent $event): void",
            dispatch_product_variant_updated_event,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("eventBus", args[0].clone())?;
    Ok(Value::Null)
}

/// `dispatchProductVariantCreatedEvent()`.
fn dispatch_product_variant_created_event(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let variant = event.call("getSubject", &[])?;
    assert::is_instance_of(&[
        &variant,
        &Value::from(r"Sylius\Component\Core\Model\ProductVariantInterface"),
    ])?;
    this.get("eventBus")?.call(
        "dispatch",
        &[&construct(
            r"Sylius\Component\Core\Event\ProductVariantCreated",
            &[&variant.call("getCode", &[])?],
        )?],
    )?;
    Ok(Value::Null)
}

/// `dispatchProductVariantUpdatedEvent()`.
fn dispatch_product_variant_updated_event(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let variant = event.call("getSubject", &[])?;
    assert::is_instance_of(&[
        &variant,
        &Value::from(r"Sylius\Component\Core\Model\ProductVariantInterface"),
    ])?;
    this.get("eventBus")?.call(
        "dispatch",
        &[&construct(
            r"Sylius\Component\Core\Event\ProductVariantUpdated",
            &[&variant.call("getCode", &[])?],
        )?],
    )?;
    Ok(Value::Null)
}
