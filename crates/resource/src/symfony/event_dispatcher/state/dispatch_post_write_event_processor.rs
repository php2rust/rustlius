//! `DispatchPostWriteEventProcessor`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Symfony/EventDispatcher/State/DispatchPostWriteEventProcessor.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Resource\Symfony\EventDispatcher\State\DispatchPostWriteEventProcessor";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\State\ProcessorInterface"])
        .import(&[
            r"Sylius\Resource\Context\Context",
            r"Sylius\Resource\Metadata\Operation",
            r"Sylius\Resource\State\ProcessorInterface",
            r"Sylius\Resource\Symfony\EventDispatcher\OperationEventDispatcherInterface",
            r"Sylius\Resource\Symfony\EventDispatcher\OperationEventHandlerInterface",
        ])
        .property("private ProcessorInterface $processor")
        .property("private OperationEventDispatcherInterface $operationEventDispatcher")
        .property("private OperationEventHandlerInterface $eventHandler")
        .method(
            "__construct(\
                 ProcessorInterface $processor, OperationEventDispatcherInterface \
                 $operationEventDispatcher, OperationEventHandlerInterface $eventHandler)",
            constructor,
        )
        .method(
            "process(mixed $data, Operation $operation, Context $context): mixed",
            process,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("processor", args[0].clone())?;
    this.set("operationEventDispatcher", args[1].clone())?;
    this.set("eventHandler", args[2].clone())?;
    Ok(Value::Null)
}

/// `process()`.
fn process(this: &Value, args: &[Value]) -> Outcome {
    let mut data = args[0].clone();
    let operation = &args[1];
    let context = &args[2];
    data = this
        .get("processor")?
        .call("process", &[&data, operation, context])?;
    if data.is_a(r"Symfony\Component\HttpFoundation\Response") {
        return Ok(data);
    }
    let operation_event = this
        .get("operationEventDispatcher")?
        .call("dispatchPostEvent", &[&data, operation, context])?;
    let event_response = this
        .get("eventHandler")?
        .call("handlePostProcessEvent", &[&operation_event, context])?;
    if !event_response.is_null() {
        return Ok(event_response);
    }
    Ok(data)
}
