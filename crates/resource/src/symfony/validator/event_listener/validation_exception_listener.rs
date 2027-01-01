//! `ValidationExceptionListener`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Symfony/Validator/EventListener/ValidationExceptionListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Resource\Symfony\Validator\EventListener\ValidationExceptionListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Symfony\Component\HttpKernel\Event\ExceptionEvent",
            r"Symfony\Component\Serializer\SerializerInterface",
        ])
        .property("private ?SerializerInterface $serializer")
        .method(
            "__construct(?SerializerInterface $serializer = null)",
            constructor,
        )
        .method(
            "onKernelException(ExceptionEvent $event): void",
            on_kernel_exception,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("serializer", args[0].clone())?;
    Ok(Value::Null)
}

/// `onKernelException()`.
fn on_kernel_exception(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let exception = event.call("getThrowable", &[])?;
    if !exception.is_a(r"Sylius\Resource\Symfony\Validator\Exception\ConstraintViolationListAwareExceptionInterface") {
return Ok(Value::Null);
}
    if this.get("serializer")?.is_null() {
        return Err(php::exception(
            "LogicException",
            &[&Value::from(
                "The Symfony Serializer is not available. Try running \"composer require \
                 symfony/serializer\".",
            )],
        )?);
    }
    let request = event.call("getRequest", &[])?;
    let format = request.call("getRequestFormat", &[])?;
    let mime_type = request.call("getMimeType", &[&format])?;
    event.call("setResponse", &[&construct(r"Symfony\Component\HttpFoundation\Response", &[&this.get("serializer")?.call("serialize", &[&exception.call("getConstraintViolationList", &[])?, &format])?, &Value::from(422), &Value::from(php_array!["Content-Type" => php::sprintf(&[&Value::from("%s; charset=utf-8"), &mime_type])?, "X-Content-Type-Options" => "nosniff", "X-Frame-Options" => "deny"])])?])?;
    Ok(Value::Null)
}
