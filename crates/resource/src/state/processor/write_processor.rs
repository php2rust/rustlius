//! `WriteProcessor`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/State/Processor/WriteProcessor.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\State\Processor\WriteProcessor";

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
        .property("private ProcessorInterface $locatorProcessor")
        .method(
            "__construct(ProcessorInterface $processor, ProcessorInterface $locatorProcessor)",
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
    this.set("locatorProcessor", args[1].clone())?;
    Ok(Value::Null)
}

/// `process()`.
fn process(this: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    let operation = &args[1];
    let context = &args[2];
    if data.is_a(r"Symfony\Component\HttpFoundation\Response")
        || !(match operation.call("canWrite", &[])? {
            Value::Null => Value::from(true),
            value => value,
        })
        .is_truthy()
        || !operation.call("getProcessor", &[])?.is_truthy()
    {
        return this
            .get("processor")?
            .call("process", &[data, operation, context]);
    }
    match php::attempt(|| {
        this.get("processor")?.call(
            "process",
            &[
                &this
                    .get("locatorProcessor")?
                    .call("process", &[data, operation, context])?,
                operation,
                context,
            ],
        )
    }) {
        Ok(value) => Ok(value),
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[r"Sylius\Resource\Exception\WriteResourceException"],
            ) =>
        {
            let exception = php::caught(thrown);
            let request = match context.call(
                "get",
                &[&Value::from(
                    r"Sylius\Resource\Context\Option\RequestOption",
                )],
            )? {
                Value::Null => Value::Null,
                object => object.call("request", &[])?,
            };
            (match request.clone() {
                Value::Null => Value::Null,
                object => object.get("attributes")?,
            })
            .call(
                "set",
                &[&Value::from("error"), &exception.call("getMessage", &[])?],
            )?;
            this.get("processor")?
                .call("process", &[&Value::Null, operation, context])
        }
        Err(thrown) => Err(thrown),
    }
}
