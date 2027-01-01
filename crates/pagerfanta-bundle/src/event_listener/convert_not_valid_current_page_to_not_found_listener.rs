//! `ConvertNotValidCurrentPageToNotFoundListener`.
//!
//! Upstream: babdev/pagerfanta-bundle/src/EventListener/ConvertNotValidCurrentPageToNotFoundListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"BabDev\PagerfantaBundle\EventListener\ConvertNotValidCurrentPageToNotFoundListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[r"Symfony\Component\HttpKernel\Event\ExceptionEvent"])
        .method(
            "onKernelException(ExceptionEvent $event): void",
            on_kernel_exception,
        )
        .register();
}

/// `onKernelException()`.
fn on_kernel_exception(_: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let throwable = event.call("getThrowable", &[])?;
    if throwable.is_a(r"Pagerfanta\Exception\NotValidCurrentPageException") {
        event.call(
            "setThrowable",
            &[&construct(
                r"Symfony\Component\HttpKernel\Exception\NotFoundHttpException",
                &[&Value::from("Page Not Found"), &throwable],
            )?],
        )?;
    }
    Ok(Value::Null)
}
