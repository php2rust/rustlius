//! `SyliusGetHttpRequestAction`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/PaymentRequest/Action/SyliusGetHttpRequestAction.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\PayumBundle\PaymentRequest\Action\SyliusGetHttpRequestAction";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Payum\Core\Action\ActionInterface"])
        .import(&[
            r"Payum\Core\Request\GetHttpRequest",
            r"Sylius\Bundle\PayumBundle\PaymentRequest\Context\PaymentRequestContextInterface",
        ])
        .property("private PaymentRequestContextInterface $payumApiContext")
        .method(
            "__construct(PaymentRequestContextInterface $payumApiContext)",
            constructor,
        )
        .method("execute($request): void", execute)
        .method(
            "private updateRequest(GetHttpRequest $request): void",
            update_request,
        )
        .method("supports($request): bool", supports)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("payumApiContext", args[0].clone())?;
    Ok(Value::Null)
}

/// `execute()`.
fn execute(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    call_static(
        r"Payum\Core\Exception\RequestNotSupportedException",
        "assertSupports",
        &[this, request],
    )?;
    this.call("updateRequest", &[request])?;
    Ok(Value::Null)
}

/// `updateRequest()`.
fn update_request(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let payment_request = this
        .get("payumApiContext")?
        .call("getPaymentRequest", &[])?;
    let payload = payment_request.call("getPayload", &[])?;
    let http_request = match payload.item(&Value::from("http_request"))? {
        Value::Null => Value::from(PhpArray::new()),
        value => value,
    };
    request.set(
        "query",
        match http_request.item(&Value::from("query"))? {
            Value::Null => Value::from(PhpArray::new()),
            value => value,
        },
    )?;
    request.set(
        "request",
        match http_request.item(&Value::from("request"))? {
            Value::Null => Value::from(PhpArray::new()),
            value => value,
        },
    )?;
    request.set(
        "method",
        match http_request.item(&Value::from("method"))? {
            Value::Null => "POST".into(),
            value => value,
        },
    )?;
    request.set(
        "uri",
        match http_request.item(&Value::from("uri"))? {
            Value::Null => "".into(),
            value => value,
        },
    )?;
    request.set(
        "clientIp",
        match http_request.item(&Value::from("client_ip"))? {
            Value::Null => "".into(),
            value => value,
        },
    )?;
    request.set(
        "userAgent",
        match http_request.item(&Value::from("user_agent"))? {
            Value::Null => "".into(),
            value => value,
        },
    )?;
    request.set(
        "content",
        match http_request.item(&Value::from("content"))? {
            Value::Null => "".into(),
            value => value,
        },
    )?;
    if php::property_exists(&[request, &Value::from("headers")])?.is_truthy() {
        request.set(
            "headers",
            match http_request.item(&Value::from("headers"))? {
                Value::Null => Value::from(PhpArray::new()),
                value => value,
            },
        )?;
    }
    Ok(Value::Null)
}

/// `supports()`.
fn supports(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    Ok(Value::from(
        this.get("payumApiContext")?
            .call("isEnabled", &[])?
            .is_truthy()
            && request.is_a(r"Payum\Core\Request\GetHttpRequest"),
    ))
}
