//! `OperationEventHandler`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Symfony/EventDispatcher/OperationEventHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Symfony\EventDispatcher\OperationEventHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\Symfony\EventDispatcher\OperationEventHandlerInterface"])
        .import(&[
            r"Sylius\Resource\Context\Context",
            r"Sylius\Resource\Symfony\Routing\RedirectHandlerInterface",
            r"Sylius\Resource\Symfony\Session\Flash\FlashHelperInterface",
            r"Symfony\Component\HttpFoundation\Response",
        ])
        .property("private RedirectHandlerInterface $redirectHandler")
        .property("private FlashHelperInterface $flashHelper")
        .method(
            "__construct(\
                 RedirectHandlerInterface $redirectHandler, FlashHelperInterface $flashHelper)",
            constructor,
        )
        .method(
            "handlePreProcessEvent(\
                 OperationEvent $event, Context $context, ?string $newOperation = null): \
                 ?Response",
            handle_pre_process_event,
        )
        .method(
            "handlePostProcessEvent(OperationEvent $event, Context $context): ?Response",
            handle_post_process_event,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("redirectHandler", args[0].clone())?;
    this.set("flashHelper", args[1].clone())?;
    Ok(Value::Null)
}

/// `handlePreProcessEvent()`.
fn handle_pre_process_event(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let context = &args[1];
    let new_operation = &args[2];
    if !event.call("isStopped", &[])?.is_truthy() {
        return Ok(Value::Null);
    }
    let request = match context.call(
        "get",
        &[&Value::from(
            r"Sylius\Resource\Context\Option\RequestOption",
        )],
    )? {
        Value::Null => Value::Null,
        object => object.call("request", &[])?,
    };
    if !same(
        &Value::from("html"),
        &match request.clone() {
            Value::Null => Value::Null,
            object => object.call("getRequestFormat", &[])?,
        },
    ) {
        return Err(php::exception(
            r"Symfony\Component\HttpKernel\Exception\HttpException",
            &[
                &event.call("getErrorCode", &[])?,
                &event.call("getMessage", &[])?,
            ],
        )?);
    }
    this.get("flashHelper")?
        .call("addFlashFromEvent", &[event, context])?;
    let operation_event_response = event.call("getResponse", &[])?;
    if !operation_event_response.is_null() {
        return Ok(operation_event_response);
    }
    let operation = event.call("getOperation", &[])?;
    if operation.is_a(r"Sylius\Resource\Metadata\HttpOperation") && !request.is_null() {
        if new_operation.is_null() {
            return this.get("redirectHandler")?.call(
                "redirectToResource",
                &[&event.call("getSubject", &[])?, &operation, &request],
            );
        }
        return this.get("redirectHandler")?.call(
            "redirectToOperation",
            &[
                &event.call("getSubject", &[])?,
                &operation,
                &request,
                new_operation,
            ],
        );
    }
    Ok(Value::Null)
}

/// `handlePostProcessEvent()`.
fn handle_post_process_event(_: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let context = &args[1];
    let request = match context.call(
        "get",
        &[&Value::from(
            r"Sylius\Resource\Context\Option\RequestOption",
        )],
    )? {
        Value::Null => Value::Null,
        object => object.call("request", &[])?,
    };
    if !same(
        &Value::from("html"),
        &match request.clone() {
            Value::Null => Value::Null,
            object => object.call("getRequestFormat", &[])?,
        },
    ) {
        return Ok(Value::Null);
    }
    event.call("getResponse", &[])
}
