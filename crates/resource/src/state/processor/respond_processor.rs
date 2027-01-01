//! `RespondProcessor`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/State/Processor/RespondProcessor.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\State\Processor\RespondProcessor";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\State\ProcessorInterface"])
        .import(&[
            r"Sylius\Resource\Context\Context",
            r"Sylius\Resource\Metadata\Operation",
            r"Sylius\Resource\State\ResponderInterface",
        ])
        .property("private ResponderInterface $responder")
        .method("__construct(ResponderInterface $responder)", constructor)
        .method(
            "process(mixed $data, Operation $operation, Context $context): mixed",
            process,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("responder", args[0].clone())?;
    Ok(Value::Null)
}

/// `process()`.
fn process(this: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    let operation = &args[1];
    let context = &args[2];
    if data.is_a(r"Symfony\Component\HttpFoundation\Response") {
        return Ok(data.clone());
    }
    let response = this
        .get("responder")?
        .call("respond", &[data, operation, context])?;
    assert::is_instance_of(&[
        &response,
        &Value::from(r"Symfony\Component\HttpFoundation\Response"),
    ])?;
    Ok(response)
}
