//! `ResourceDeleteExceptionListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/EventListener/ResourceDeleteExceptionListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\EventListener\ResourceDeleteExceptionListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Symfony\Component\HttpFoundation\RedirectResponse",
            r"Symfony\Component\HttpFoundation\RequestStack",
            r"Symfony\Component\HttpKernel\Event\ExceptionEvent",
            r"Symfony\Component\Routing\Generator\UrlGeneratorInterface",
        ])
        .property("private UrlGeneratorInterface $router")
        .property("private RequestStack $requestStack")
        .method(
            "__construct(UrlGeneratorInterface $router, RequestStack $requestStack)",
            constructor,
        )
        .method(
            "onResourceDeleteException(ExceptionEvent $event): void",
            on_resource_delete_exception,
        )
        .method(
            "private createRedirectResponse(\
                 string $originalRoute, string $targetAction): RedirectResponse",
            create_redirect_response,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("router", args[0].clone())?;
    this.set("requestStack", args[1].clone())?;
    Ok(Value::Null)
}

/// `onResourceDeleteException()`.
fn on_resource_delete_exception(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let exception = event.call("getThrowable", &[])?;
    if !exception.is_a(r"Sylius\Component\Core\Exception\ResourceDeleteException") {
        return Ok(Value::Null);
    }
    let event_request = event.call("getRequest", &[])?;
    if event_request
        .get("attributes")?
        .call("has", &[&Value::from("_api_operation")])?
        .is_truthy()
    {
        return Ok(Value::Null);
    }
    call_static(r"Sylius\Bundle\CoreBundle\Provider\FlashBagProvider", "getFlashBag", &[&this.get("requestStack")?])?.call("add", &[&Value::from("error"), &Value::from(php_array!["message" => "sylius.resource.delete_error", "parameters" => Value::from(php_array!["%resource%" => exception.call("getResourceName", &[])?])])])?;
    let request_attributes = event_request.get("attributes")?;
    let original_route =
        request_attributes.call("get", &[&Value::from("_route"), &Value::from("")])?;
    let referrer = event_request
        .get("headers")?
        .call("get", &[&Value::from("referer")])?;
    if !referrer.is_null() {
        event.call(
            "setResponse",
            &[&construct(
                r"Symfony\Component\HttpFoundation\RedirectResponse",
                &[&referrer],
            )?],
        )?;
        return Ok(Value::Null);
    }
    event.call(
        "setResponse",
        &[&this.call(
            "createRedirectResponse",
            &[&original_route, &Value::from("index")],
        )?],
    )?;
    Ok(Value::Null)
}

/// `createRedirectResponse()`.
fn create_redirect_response(this: &Value, args: &[Value]) -> Outcome {
    let original_route = &args[0];
    let target_action = &args[1];
    let redirect_route =
        php::str_replace(&[&Value::from("delete"), target_action, original_route])?;
    construct(
        r"Symfony\Component\HttpFoundation\RedirectResponse",
        &[&this.get("router")?.call("generate", &[&redirect_route])?],
    )
}
