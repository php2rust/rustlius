//! `ReplyToHttpResponseListener`.
//!
//! Upstream: payum/payum-bundle/EventListener/ReplyToHttpResponseListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Bundle\PayumBundle\EventListener\ReplyToHttpResponseListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Payum\Bundle\PayumBundle\ReplyToSymfonyResponseConverter",
            r"Symfony\Component\HttpKernel\Event\ExceptionEvent",
        ])
        .property("private ReplyToSymfonyResponseConverter $replyToSymfonyResponseConverter")
        .setter(
            "__construct(ReplyToSymfonyResponseConverter $replyToSymfonyResponseConverter)",
            "replyToSymfonyResponseConverter",
        )
        .method(
            "onKernelException(ExceptionEvent $event): void",
            on_kernel_exception,
        )
        .register();
}

/// `onKernelException()`.
fn on_kernel_exception(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    if false
        == event
            .call("getThrowable", &[])?
            .is_a(r"Payum\Core\Reply\ReplyInterface")
    {
        return Ok(Value::Null);
    }
    let throwable = event.call("getThrowable", &[])?;
    let response = this
        .get("replyToSymfonyResponseConverter")?
        .call("convert", &[&throwable])?;
    event.call("allowCustomResponseCode", &[])?;
    event.call("setResponse", &[&response])?;
    Ok(Value::Null)
}
