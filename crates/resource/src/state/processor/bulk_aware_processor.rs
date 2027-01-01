//! `BulkAwareProcessor`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/State/Processor/BulkAwareProcessor.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\State\Processor\BulkAwareProcessor";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\State\ProcessorInterface"])
        .import(&[
            r"Sylius\Resource\Context\Context",
            r"Sylius\Resource\Metadata\Operation",
            r"Sylius\Resource\State\ProcessorInterface",
        ])
        .property("private ProcessorInterface $processor")
        .method("__construct(ProcessorInterface $processor)", constructor)
        .method(
            "process(mixed $data, Operation $operation, Context $context): mixed",
            process,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("processor", args[0].clone())?;
    Ok(Value::Null)
}

/// `process()`.
fn process(this: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    let operation = &args[1];
    let context = &args[2];
    if !operation.is_a(r"Sylius\Resource\Metadata\BulkOperationInterface")
        || !php::is_iterable(&[data])?.is_truthy()
    {
        return this
            .get("processor")?
            .call("process", &[data, operation, context]);
    }
    for (_, item) in data.pairs()? {
        this.get("processor")?
            .call("process", &[&item, operation, context])?;
    }
    Ok(Value::Null)
}
