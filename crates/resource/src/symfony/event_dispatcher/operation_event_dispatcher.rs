//! `OperationEventDispatcher`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Symfony/EventDispatcher/OperationEventDispatcher.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Symfony\EventDispatcher\OperationEventDispatcher";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\Symfony\EventDispatcher\OperationEventDispatcherInterface"])
        .import(&[
            r"Sylius\Resource\Context\Context",
            r"Sylius\Resource\Metadata\Operation",
            r"Symfony\Component\EventDispatcher\EventDispatcherInterface",
        ])
        .property("private EventDispatcherInterface $eventDispatcher")
        .method(
            "__construct(EventDispatcherInterface $eventDispatcher)",
            constructor,
        )
        .method(
            "dispatch(mixed $data, Operation $operation, Context $context): OperationEvent",
            dispatch,
        )
        .method(
            "dispatchBulkEvent(\
                 mixed $data, Operation $operation, Context $context): OperationEvent",
            dispatch_bulk_event,
        )
        .method(
            "dispatchPreEvent(\
                 mixed $data, Operation $operation, Context $context): OperationEvent",
            dispatch_pre_event,
        )
        .method(
            "dispatchPostEvent(\
                 mixed $data, Operation $operation, Context $context): OperationEvent",
            dispatch_post_event,
        )
        .method(
            "dispatchInitializeEvent(\
                 mixed $data, Operation $operation, Context $context): OperationEvent",
            dispatch_initialize_event,
        )
        .method(
            "private dispatchEvent(\
                 mixed $data, Operation $operation, Context $context, ?string $eventType = \
                 null): OperationEvent",
            dispatch_event,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("eventDispatcher", args[0].clone())?;
    Ok(Value::Null)
}

/// `dispatch()`.
fn dispatch(this: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    let operation = &args[1];
    let context = &args[2];
    this.call("dispatchEvent", &[data, operation, context])
}

/// `dispatchBulkEvent()`.
fn dispatch_bulk_event(this: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    let operation = &args[1];
    let context = &args[2];
    this.call(
        "dispatchEvent",
        &[data, operation, context, &Value::from("bulk")],
    )
}

/// `dispatchPreEvent()`.
fn dispatch_pre_event(this: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    let operation = &args[1];
    let context = &args[2];
    this.call(
        "dispatchEvent",
        &[data, operation, context, &Value::from("pre")],
    )
}

/// `dispatchPostEvent()`.
fn dispatch_post_event(this: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    let operation = &args[1];
    let context = &args[2];
    this.call(
        "dispatchEvent",
        &[data, operation, context, &Value::from("post")],
    )
}

/// `dispatchInitializeEvent()`.
fn dispatch_initialize_event(this: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    let operation = &args[1];
    let context = &args[2];
    this.call(
        "dispatchEvent",
        &[data, operation, context, &Value::from("initialize")],
    )
}

/// `dispatchEvent()`.
fn dispatch_event(this: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    let operation = &args[1];
    let context = &args[2];
    let event_type = &args[3];
    let operation_event = construct(
        r"Sylius\Resource\Symfony\EventDispatcher\OperationEvent",
        &[
            data,
            &Value::from(
                php_array!["operation" => operation.clone(), "context" => context.clone()],
            ),
        ],
    )?;
    let resource = operation.call("getResource", &[])?;
    if resource.is_null() {
        return Ok(operation_event);
    }
    let event_name = php::sprintf(&[
        &Value::from("%s.%s.%s%s"),
        &match resource.call("getApplicationName", &[])? {
            Value::Null => "".into(),
            value => value,
        },
        &match resource.call("getName", &[])? {
            Value::Null => "".into(),
            value => value,
        },
        &if event_type.is_truthy() {
            php::concat(&[event_type, &Value::from("_")])?
        } else {
            "".into()
        },
        &match operation.call("getEventShortName", &[])? {
            Value::Null => "".into(),
            value => value,
        },
    ])?;
    this.get("eventDispatcher")?
        .call("dispatch", &[&operation_event, &event_name])?;
    Ok(operation_event)
}
