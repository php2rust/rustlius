//! `EventDispatcherBulkAwareProcessor`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/State/Processor/EventDispatcherBulkAwareProcessor.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\State\Processor\EventDispatcherBulkAwareProcessor";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\State\ProcessorInterface"])
        .import(&[
            r"Sylius\Resource\Context\Context",
            r"Sylius\Resource\Metadata\Operation",
            r"Sylius\Resource\State\ProcessorInterface",
            r"Sylius\Resource\Symfony\EventDispatcher\OperationEventDispatcherInterface",
        ])
        .property("private ProcessorInterface $decorated")
        .property("private OperationEventDispatcherInterface $operationEventDispatcher")
        .method(
            "__construct(\
                 ProcessorInterface $decorated, OperationEventDispatcherInterface \
                 $operationEventDispatcher)",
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
    this.set("decorated", args[0].clone())?;
    this.set("operationEventDispatcher", args[1].clone())?;
    Ok(Value::Null)
}

/// `process()`.
fn process(this: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    let operation = &args[1];
    let context = &args[2];
    if operation.is_a(r"Sylius\Resource\Metadata\BulkOperationInterface")
        && php::is_iterable(&[data])?.is_truthy()
    {
        this.get("operationEventDispatcher")?
            .call("dispatchBulkEvent", &[data, operation, context])?;
    }
    this.get("decorated")?
        .call("process", &[data, operation, context])
}
