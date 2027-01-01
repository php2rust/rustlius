//! `KernelRequestEventSubscriber`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/EventSubscriber/KernelRequestEventSubscriber.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\EventSubscriber\KernelRequestEventSubscriber";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Component\EventDispatcher\EventSubscriberInterface"])
        .import(&[r"Symfony\Component\HttpKernel\Event\RequestEvent"])
        .property("private bool $apiEnabled")
        .property("private string $apiRoute")
        .method(
            "__construct(bool $apiEnabled, string $apiRoute)",
            constructor,
        )
        .method("static getSubscribedEvents(): array", get_subscribed_events)
        .method("validateApi(RequestEvent $event): void", validate_api)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("apiEnabled", args[0].clone())?;
    this.set("apiRoute", args[1].clone())?;
    Ok(Value::Null)
}

/// `getSubscribedEvents()`.
fn get_subscribed_events(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(
        php_array!["kernel.request" => Value::from(php_array!["validateApi", 65])],
    ))
}

/// `validateApi()`.
fn validate_api(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let path_info =
        php::rawurldecode(&[&event.call("getRequest", &[])?.call("getPathInfo", &[])?])?;
    if same(&this.get("apiEnabled")?, &Value::from(false))
        && php::str_contains(&[&path_info, &this.get("apiRoute")?])?.is_truthy()
    {
        return Err(php::exception(
            r"Symfony\Component\HttpKernel\Exception\NotFoundHttpException",
            &[&Value::from("Route not found")],
        )?);
    }
    Ok(Value::Null)
}
