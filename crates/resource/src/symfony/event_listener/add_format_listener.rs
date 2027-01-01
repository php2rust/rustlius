//! `AddFormatListener`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Symfony/EventListener/AddFormatListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Symfony\EventListener\AddFormatListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Negotiation\Negotiator",
            r"Sylius\Resource\Metadata\Operation\HttpOperationInitiatorInterface",
            r"Symfony\Component\HttpKernel\Event\RequestEvent",
            r"Symfony\Component\HttpKernel\Exception\NotAcceptableHttpException",
        ])
        .property("private HttpOperationInitiatorInterface $operationInitiator")
        .property("private Negotiator $negotiator")
        .method(
            "__construct(\
                 HttpOperationInitiatorInterface $operationInitiator, Negotiator $negotiator)",
            constructor,
        )
        .method(
            "onKernelRequest(RequestEvent $event): void",
            on_kernel_request,
        )
        .method(
            "private getNotAcceptableHttpException(\
                 string $accept, array $mimeTypes): NotAcceptableHttpException",
            get_not_acceptable_http_exception,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("operationInitiator", args[0].clone())?;
    this.set("negotiator", args[1].clone())?;
    Ok(Value::Null)
}

/// `onKernelRequest()`.
fn on_kernel_request(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let request = event.call("getRequest", &[])?;
    let operation = this
        .get("operationInitiator")?
        .call("initializeOperation", &[&request])?;
    if operation.is_null() {
        return Ok(Value::Null);
    }
    let mime_types = Value::from(php_array![
        "text/html",
        "application/json",
        "application/xml"
    ]);
    let accept = request
        .get("headers")?
        .call("get", &[&Value::from("Accept")])?;
    if !accept.is_null() {
        let media_type = this
            .get("negotiator")?
            .call("getBest", &[&accept, &mime_types])?;
        if !media_type.is_null() {
            request.call(
                "setRequestFormat",
                &[&request.call("getFormat", &[&media_type.call("getType", &[])?])?],
            )?;
            return Ok(Value::Null);
        }
    }
    let request_format = request.call("getRequestFormat", &[&Value::Null])?;
    if !request_format.is_null() {
        let mime_type = request.call("getMimeType", &[&request_format])?;
        if php::in_array(&[&mime_type, &mime_types, &Value::from(true)])?.is_truthy() {
            return Ok(Value::Null);
        }
        return Err(php::to_thrown(&this.call(
            "getNotAcceptableHttpException",
            &[
                &match mime_type.clone() {
                    Value::Null => "".into(),
                    value => value,
                },
                &mime_types,
            ],
        )?));
    }
    Ok(Value::Null)
}

/// `getNotAcceptableHttpException()`.
fn get_not_acceptable_http_exception(_: &Value, args: &[Value]) -> Outcome {
    let accept = &args[0];
    let mime_types = &args[1];
    construct(
        r"Symfony\Component\HttpKernel\Exception\NotAcceptableHttpException",
        &[&php::sprintf(&[
            &Value::from(
                "Requested format \"%s\" is not supported. Supported MIME types are \"%s\".",
            ),
            accept,
            &php::implode(&[&Value::from("\", \""), mime_types])?,
        ])?],
    )
}
