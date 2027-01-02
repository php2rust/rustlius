//! `GetHttpRequestAction`.
//!
//! Upstream: payum/payum-bundle/Action/GetHttpRequestAction.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Bundle\PayumBundle\Action\GetHttpRequestAction";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Payum\Core\Action\ActionInterface"])
        .import(&[
            r"Payum\Core\Request\GetHttpRequest",
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\HttpFoundation\RequestStack",
        ])
        .property("protected $httpRequest")
        .property("protected $httpRequestStack")
        .setter(
            "setHttpRequest(?Request $httpRequest = null): void",
            "httpRequest",
        )
        .setter(
            "setHttpRequestStack(?RequestStack $httpRequestStack = null): void",
            "httpRequestStack",
        )
        .method("execute($request): void", execute)
        .method("supports($request)", supports)
        .method(
            "protected updateRequest(GetHttpRequest $request, Request $httpRequest): void",
            update_request,
        )
        .register();
}

/// `execute()`.
fn execute(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    call_static(
        r"Payum\Core\Exception\RequestNotSupportedException",
        "assertSupports",
        &[this, request],
    )?;
    if this
        .get("httpRequest")?
        .is_a(r"Symfony\Component\HttpFoundation\Request")
    {
        this.call("updateRequest", &[request, &this.get("httpRequest")?])?;
    } else if this
        .get("httpRequestStack")?
        .is_a(r"Symfony\Component\HttpFoundation\RequestStack")
    {
        let main_request = this.get("httpRequestStack")?.call("getMainRequest", &[])?;
        if !main_request.is_null() {
            this.call("updateRequest", &[request, &main_request])?;
        }
    }
    Ok(Value::Null)
}

/// `supports()`.
fn supports(_: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    Ok(Value::from(
        request.is_a(r"Payum\Core\Request\GetHttpRequest"),
    ))
}

/// `updateRequest()`.
fn update_request(_: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let http_request = &args[1];
    request.set("query", http_request.get("query")?.call("all", &[])?)?;
    request.set("request", http_request.get("request")?.call("all", &[])?)?;
    request.set("headers", http_request.get("headers")?.call("all", &[])?)?;
    request.set("method", http_request.call("getMethod", &[])?)?;
    request.set("uri", http_request.call("getUri", &[])?)?;
    request.set("clientIp", http_request.call("getClientIp", &[])?)?;
    request.set(
        "userAgent",
        http_request
            .get("headers")?
            .call("get", &[&Value::from("User-Agent")])?,
    )?;
    request.set("content", http_request.call("getContent", &[])?)?;
    Ok(Value::Null)
}
