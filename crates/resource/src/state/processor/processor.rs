//! `Processor`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/State/Processor.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\State\Processor";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\State\ProcessorInterface"])
        .import(&[
            r"Psr\Container\ContainerInterface",
            r"Sylius\Resource\Context\Context",
            r"Sylius\Resource\Metadata\Operation",
        ])
        .property("private ContainerInterface $locator")
        .method("__construct(ContainerInterface $locator)", constructor)
        .method(
            "process(mixed $data, Operation $operation, Context $context): mixed",
            process,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("locator", args[0].clone())?;
    Ok(Value::Null)
}

/// `process()`.
fn process(this: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    let operation = &args[1];
    let context = &args[2];
    let processor = operation.call("getProcessor", &[])?;
    if processor.is_null() {
        return Ok(Value::Null);
    }
    if php::is_callable(&[&processor])?.is_truthy() {
        return processor.run(&[data, operation, context]);
    }
    if !this.get("locator")?.call("has", &[&processor])?.is_truthy() {
        return Err(php::exception(
            "RuntimeException",
            &[&php::sprintf(&[
                &Value::from("Processor \"%s\" not found on operation \"%s\""),
                &processor,
                &match operation.call("getName", &[])? {
                    Value::Null => "".into(),
                    value => value,
                },
            ])?],
        )?);
    }
    let processor_instance = this.get("locator")?.call("get", &[&processor])?;
    assert::is_instance_of(&[
        &processor_instance,
        &Value::from(r"Sylius\Resource\State\ProcessorInterface"),
    ])?;
    processor_instance.call("process", &[data, operation, context])
}
