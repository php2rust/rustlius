//! `ApplyStateMachineTransitionProcessor`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/StateMachine/State/ApplyStateMachineTransitionProcessor.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\StateMachine\State\ApplyStateMachineTransitionProcessor";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\State\ProcessorInterface"])
        .import(&[
            r"Sylius\Resource\Context\Context",
            r"Sylius\Resource\Metadata\Operation",
            r"Sylius\Resource\StateMachine\OperationStateMachineInterface",
            r"Sylius\Resource\State\ProcessorInterface",
        ])
        .property("private OperationStateMachineInterface $stateMachine")
        .property("private ?ProcessorInterface $writeProcessor")
        .method(
            "__construct(\
                 OperationStateMachineInterface $stateMachine, ?ProcessorInterface \
                 $writeProcessor = null)",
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
    this.set("stateMachine", args[0].clone())?;
    this.set("writeProcessor", args[1].clone())?;
    Ok(Value::Null)
}

/// `process()`.
fn process(this: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    let operation = &args[1];
    let context = &args[2];
    if php::is_object(&[data])?.is_truthy()
        && this
            .get("stateMachine")?
            .call("can", &[data, operation, context])?
            .is_truthy()
    {
        this.get("stateMachine")?
            .call("apply", &[data, operation, context])?;
    }
    Ok(match this.get("writeProcessor")? {
        Value::Null => Value::Null,
        object => object.call("process", &[data, operation, context])?,
    })
}
