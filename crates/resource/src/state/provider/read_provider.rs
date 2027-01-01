//! `ReadProvider`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/State/Provider/ReadProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\State\Provider\ReadProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\State\ProviderInterface"])
        .import(&[
            r"Sylius\Resource\Context\Context",
            r"Sylius\Resource\Metadata\Operation",
            r"Sylius\Resource\State\ProviderInterface",
        ])
        .property("private ProviderInterface $provider")
        .method("__construct(ProviderInterface $provider)", constructor)
        .method(
            "provide(Operation $operation, Context $context): object|array|null",
            provide,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("provider", args[0].clone())?;
    Ok(Value::Null)
}

/// `provide()`.
fn provide(this: &Value, args: &[Value]) -> Outcome {
    let operation = &args[0];
    let context = &args[1];
    let request = match context.call(
        "get",
        &[&Value::from(
            r"Sylius\Resource\Context\Option\RequestOption",
        )],
    )? {
        Value::Null => Value::Null,
        object => object.call("request", &[])?,
    };
    if operation.is_a(r"Sylius\Resource\Metadata\CreateOperationInterface")
        || !(match operation.call("canRead", &[])? {
            Value::Null => Value::from(true),
            value => value,
        })
        .is_truthy()
    {
        return Ok(Value::Null);
    }
    let data = this
        .get("provider")?
        .call("provide", &[operation, context])?;
    if data.is_null() {
        return Err(php::exception(
            r"Symfony\Component\HttpKernel\Exception\NotFoundHttpException",
            &[&Value::from("Resource has not been found.")],
        )?);
    }
    (match request.clone() {
        Value::Null => Value::Null,
        object => object.get("attributes")?,
    })
    .call("set", &[&Value::from("data"), &data])?;
    Ok(data)
}
