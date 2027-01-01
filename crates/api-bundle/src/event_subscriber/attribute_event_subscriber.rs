//! `AttributeEventSubscriber`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/EventSubscriber/AttributeEventSubscriber.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\EventSubscriber\AttributeEventSubscriber";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Component\EventDispatcher\EventSubscriberInterface"])
        .import(&[
            r"Sylius\Component\Registry\ServiceRegistryInterface",
            r"Symfony\Component\HttpKernel\Event\ViewEvent",
        ])
        .property("private ServiceRegistryInterface $attributeTypeRegistry")
        .method(
            "__construct(ServiceRegistryInterface $attributeTypeRegistry)",
            constructor,
        )
        .method("static getSubscribedEvents(): array", get_subscribed_events)
        .method(
            "assignStorageType(ViewEvent $event): void",
            assign_storage_type,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("attributeTypeRegistry", args[0].clone())?;
    Ok(Value::Null)
}

/// `getSubscribedEvents()`.
fn get_subscribed_events(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(
        php_array!["kernel.view" => Value::from(php_array!["assignStorageType", 65])],
    ))
}

/// `assignStorageType()`.
fn assign_storage_type(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let attribute = event.call("getControllerResult", &[])?;
    let method = event.call("getRequest", &[])?.call("getMethod", &[])?;
    if !attribute.is_a(r"Sylius\Component\Attribute\Model\AttributeInterface")
        || !php::in_array(&[
            &method,
            &Value::from(php_array!["POST", "PUT"]),
            &Value::from(true),
        ])?
        .is_truthy()
    {
        return Ok(Value::Null);
    }
    if attribute.call("getType", &[])?.is_null()
        || same(&Value::from(""), &attribute.call("getType", &[])?)
    {
        return Ok(Value::Null);
    }
    if !attribute.call("getStorageType", &[])?.is_null()
        || !this
            .get("attributeTypeRegistry")?
            .call("has", &[&attribute.call("getType", &[])?])?
            .is_truthy()
    {
        return Ok(Value::Null);
    }
    let attribute_type = this
        .get("attributeTypeRegistry")?
        .call("get", &[&attribute.call("getType", &[])?])?;
    attribute.call(
        "setStorageType",
        &[&attribute_type.call("getStorageType", &[])?],
    )?;
    event.call("setControllerResult", &[&attribute])?;
    Ok(Value::Null)
}
