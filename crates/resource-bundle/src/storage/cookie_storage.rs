//! `CookieStorage`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Storage/CookieStorage.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\Storage\CookieStorage";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Resource\Storage\StorageInterface",
            r"Symfony\Component\EventDispatcher\EventSubscriberInterface",
        ])
        .import(&[
            r"Symfony\Component\HttpFoundation\ParameterBag",
            r"Symfony\Component\HttpKernel\Event\RequestEvent",
            r"Symfony\Component\HttpKernel\Event\ResponseEvent",
        ])
        .property("private ParameterBag $requestCookies")
        .property("private ParameterBag $responseCookies")
        .method("__construct()", constructor)
        .method("static getSubscribedEvents(): array", get_subscribed_events)
        .method(
            "onKernelRequest(RequestEvent $event): void",
            on_kernel_request,
        )
        .method(
            "onKernelResponse(ResponseEvent $event): void",
            on_kernel_response,
        )
        .method("has(string $name): bool", has)
        .method("get(string $name, $default = null)", get)
        .method("set(string $name, $value): void", set)
        .method("remove(string $name): void", remove)
        .method("all(): array", all)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.set(
        "requestCookies",
        construct(r"Symfony\Component\HttpFoundation\ParameterBag", &[])?,
    )?;
    this.set(
        "responseCookies",
        construct(r"Symfony\Component\HttpFoundation\ParameterBag", &[])?,
    )?;
    Ok(Value::Null)
}

/// `getSubscribedEvents()`.
fn get_subscribed_events(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(
        php_array!["kernel.request" => Value::from(php_array![Value::from(php_array!["onKernelRequest", 1024])]), "kernel.response" => Value::from(php_array![Value::from(php_array!["onKernelResponse", -1024])])],
    ))
}

/// `onKernelRequest()`.
fn on_kernel_request(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    if !event.call("isMainRequest", &[])?.is_truthy() {
        return Ok(Value::Null);
    }
    this.set(
        "requestCookies",
        construct(
            r"Symfony\Component\HttpFoundation\ParameterBag",
            &[&event
                .call("getRequest", &[])?
                .get("cookies")?
                .call("all", &[])?],
        )?,
    )?;
    this.set(
        "responseCookies",
        construct(r"Symfony\Component\HttpFoundation\ParameterBag", &[])?,
    )?;
    Ok(Value::Null)
}

/// `onKernelResponse()`.
fn on_kernel_response(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    if !event.call("isMainRequest", &[])?.is_truthy() {
        return Ok(Value::Null);
    }
    let response = event.call("getResponse", &[])?;
    for (name, value) in this.get("responseCookies")?.pairs()? {
        assert::null_or_string(&[&value])?;
        response.get("headers")?.call(
            "setCookie",
            &[&construct(
                r"Symfony\Component\HttpFoundation\Cookie",
                &[&name, &value],
            )?],
        )?;
    }
    this.set(
        "requestCookies",
        construct(r"Symfony\Component\HttpFoundation\ParameterBag", &[])?,
    )?;
    this.set(
        "responseCookies",
        construct(r"Symfony\Component\HttpFoundation\ParameterBag", &[])?,
    )?;
    Ok(Value::Null)
}

/// `has()`.
fn has(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    Ok(Value::from(
        !php::in_array(&[
            &this.call("get", &[name])?,
            &Value::from(php_array!["", Value::Null]),
            &Value::from(true),
        ])?
        .is_truthy(),
    ))
}

/// `get()`.
fn get(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let default = &args[1];
    this.get("responseCookies")?.call(
        "get",
        &[
            name,
            &this.get("requestCookies")?.call("get", &[name, default])?,
        ],
    )
}

/// `set()`.
fn set(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let value = &args[1];
    this.get("responseCookies")?.call("set", &[name, value])?;
    Ok(Value::Null)
}

/// `remove()`.
fn remove(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    this.call("set", &[name, &Value::Null])?;
    Ok(Value::Null)
}

/// `all()`.
fn all(this: &Value, _: &[Value]) -> Outcome {
    php::array_merge(&[
        &this.get("responseCookies")?.call("all", &[])?,
        &this.get("requestCookies")?.call("all", &[])?,
    ])
}
