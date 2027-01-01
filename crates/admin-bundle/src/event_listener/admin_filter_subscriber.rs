//! `AdminFilterSubscriber`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/EventListener/AdminFilterSubscriber.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\EventListener\AdminFilterSubscriber";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Component\EventDispatcher\EventSubscriberInterface"])
        .import(&[
            r"Sylius\Bundle\GridBundle\Storage\FilterStorageInterface",
            r"Symfony\Component\HttpKernel\Event\RequestEvent",
        ])
        .property("private FilterStorageInterface $filterStorage")
        .method(
            "__construct(FilterStorageInterface $filterStorage)",
            constructor,
        )
        .method("static getSubscribedEvents(): array", get_subscribed_events)
        .method(
            "onKernelRequest(RequestEvent $event): void",
            on_kernel_request,
        )
        .method(
            "private isIndexResourceRoute(string $route): bool",
            is_index_resource_route,
        )
        .method(
            "private isAdminSection(array $syliusParameters): bool",
            is_admin_section,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("filterStorage", args[0].clone())?;
    Ok(Value::Null)
}

/// `getSubscribedEvents()`.
fn get_subscribed_events(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(
        php_array!["kernel.request" => "onKernelRequest"],
    ))
}

/// `onKernelRequest()`.
fn on_kernel_request(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    if !event.call("isMainRequest", &[])?.is_truthy() {
        return Ok(Value::Null);
    }
    let event_request = event.call("getRequest", &[])?;
    if !same(
        &Value::from("html"),
        &event_request.call("getRequestFormat", &[])?,
    ) {
        return Ok(Value::Null);
    }
    let request_attributes = event_request.get("attributes")?;
    if request_attributes
        .call("get", &[&Value::from("_controller")])?
        .is_null()
        || !this
            .call(
                "isIndexResourceRoute",
                &[&request_attributes.call("get", &[&Value::from("_route"), &Value::from("")])?],
            )?
            .is_truthy()
        || !this
            .call(
                "isAdminSection",
                &[&request_attributes.call(
                    "get",
                    &[&Value::from("_sylius"), &Value::from(PhpArray::new())],
                )?],
            )?
            .is_truthy()
    {
        return Ok(Value::Null);
    }
    if !same(
        &this.get("filterStorage")?.call("all", &[])?,
        &event_request.get("query")?.call("all", &[])?,
    ) {
        this.get("filterStorage")?
            .call("set", &[&event_request.get("query")?.call("all", &[])?])?;
    }
    Ok(Value::Null)
}

/// `isIndexResourceRoute()`.
fn is_index_resource_route(_: &Value, args: &[Value]) -> Outcome {
    let route = &args[0];
    php::str_ends_with(&[route, &Value::from("index")])
}

/// `isAdminSection()`.
fn is_admin_section(_: &Value, args: &[Value]) -> Outcome {
    let sylius_parameters = &args[0];
    Ok(Value::from(
        sylius_parameters.has_item(&Value::from("section"))?
            && same(
                &Value::from("admin"),
                &sylius_parameters.item(&Value::from("section"))?,
            ),
    ))
}
