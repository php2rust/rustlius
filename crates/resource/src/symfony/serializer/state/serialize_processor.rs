//! `SerializeProcessor`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Symfony/Serializer/State/SerializeProcessor.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Symfony\Serializer\State\SerializeProcessor";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\State\ProcessorInterface"])
        .import(&[
            r"Sylius\Resource\Context\Context",
            r"Sylius\Resource\Metadata\Operation",
            r"Sylius\Resource\State\ProcessorInterface",
            r"Symfony\Component\Serializer\SerializerInterface",
        ])
        .property("private ProcessorInterface $processor")
        .property("private ?SerializerInterface $serializer")
        .method(
            "__construct(ProcessorInterface $processor, ?SerializerInterface $serializer)",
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
    this.set("serializer", args[1].clone())?;
    Ok(Value::Null)
}

/// `process()`.
fn process(this: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    let operation = &args[1];
    let context = &args[2];
    let request = match context.call(
        "get",
        &[&Value::from(
            r"Sylius\Resource\Context\Option\RequestOption",
        )],
    )? {
        Value::Null => Value::Null,
        object => object.call("request", &[])?,
    };
    if request.is_null() {
        return this
            .get("processor")?
            .call("process", &[data, operation, context]);
    }
    let format = request.call("getRequestFormat", &[])?;
    if same(&Value::from("html"), &format)
        || !(match operation.call("canSerialize", &[])? {
            Value::Null => Value::from(true),
            value => value,
        })
        .is_truthy()
    {
        return this
            .get("processor")?
            .call("process", &[data, operation, context]);
    }
    if this.get("serializer")?.is_null() {
        return Err(php::exception(
            "LogicException",
            &[&php::sprintf(&[
                &Value::from(
                    "You can not use the \"%s\" format if the Serializer is not available. Try \
                 running \"composer require symfony/serializer\".",
                ),
                &format,
            ])?],
        )?);
    }
    let serialized = this.get("serializer")?.call(
        "serialize",
        &[
            data,
            &format,
            &match operation.call("getNormalizationContext", &[])? {
                Value::Null => Value::from(PhpArray::new()),
                value => value,
            },
        ],
    )?;
    this.get("processor")?
        .call("process", &[&serialized, operation, context])
}
