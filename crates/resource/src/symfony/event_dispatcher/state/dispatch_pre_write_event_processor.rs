//! `DispatchPreWriteEventProcessor`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Symfony/EventDispatcher/State/DispatchPreWriteEventProcessor.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Resource\Symfony\EventDispatcher\State\DispatchPreWriteEventProcessor";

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
    let data = &args[0];
    let operation = &args[1];
    let context = &args[2];
    let operation_event = this
        .get("operationEventDispatcher")?
        .call("dispatchPreEvent", &[data, operation, context])?;
    let event_response = this.get("eventHandler")?.call(
        "handlePreProcessEvent",
        &[
            &operation_event,
            context,
            &if operation.is_a(r"Sylius\Resource\Metadata\CreateOperationInterface") {
                "index".into()
            } else {
                Value::Null
            },
        ],
    )?;
    if !event_response.is_null() {
        return Ok(event_response);
    }
    this.get("processor")?
        .call("process", &[data, operation, context])
}
