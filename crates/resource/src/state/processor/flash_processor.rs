//! `FlashProcessor`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/State/Processor/FlashProcessor.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\State\Processor\FlashProcessor";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\State\ProcessorInterface"])
        .import(&[
            r"Sylius\Resource\Context\Context",
            r"Sylius\Resource\Metadata\Operation",
            r"Sylius\Resource\State\ProcessorInterface",
            r"Sylius\Resource\Symfony\Session\Flash\FlashHelperInterface",
            r"Symfony\Component\HttpFoundation\Request",
        ])
        .property("private ProcessorInterface $processor")
        .property("private FlashHelperInterface $flashHelper")
        .method(
            "__construct(ProcessorInterface $processor, FlashHelperInterface $flashHelper)",
            constructor,
        )
        .method(
            "process(mixed $data, Operation $operation, Context $context): mixed",
            process,
        )
        .method(
            "private addFlash(Request $request, Operation $operation, Context $context): void",
            add_flash,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("processor", args[0].clone())?;
    this.set("flashHelper", args[1].clone())?;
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
    if data.is_a(r"Symfony\Component\HttpFoundation\Response")
        || request.call("isMethodSafe", &[])?.is_truthy()
        || !same(&format, &Value::from("html"))
        || !(match operation.call("canWrite", &[])? {
            Value::Null => Value::from(true),
            value => value,
        })
        .is_truthy()
    {
        return this
            .get("processor")?
            .call("process", &[data, operation, context]);
    }
    this.call("addFlash", &[&request, operation, context])?;
    this.get("processor")?
        .call("process", &[data, operation, context])
}

/// `addFlash()`.
fn add_flash(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let operation = &args[1];
    let context = &args[2];
    if request
        .get("attributes")?
        .call("has", &[&Value::from("error")])?
        .is_truthy()
    {
        this.get("flashHelper")?
            .call("addErrorFlash", &[operation, context])?;
        return Ok(Value::Null);
    }
    this.get("flashHelper")?
        .call("addSuccessFlash", &[operation, context])?;
    Ok(Value::Null)
}
