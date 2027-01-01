//! `FactoryProvider`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/State/Provider/FactoryProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\State\Provider\FactoryProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\State\ProviderInterface"])
        .import(&[
            r"Sylius\Resource\Context\Context",
            r"Sylius\Resource\Metadata\Operation",
            r"Sylius\Resource\State\FactoryInterface",
            r"Sylius\Resource\State\ProviderInterface",
        ])
        .property("private ProviderInterface $decorated")
        .property("private FactoryInterface $factory")
        .method(
            "__construct(ProviderInterface $decorated, FactoryInterface $factory)",
            constructor,
        )
        .method(
            "provide(Operation $operation, Context $context): object|array|null",
            provide,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("decorated", args[0].clone())?;
    this.set("factory", args[1].clone())?;
    Ok(Value::Null)
}

/// `provide()`.
fn provide(this: &Value, args: &[Value]) -> Outcome {
    let operation = &args[0];
    let context = &args[1];
    let mut data = this
        .get("decorated")?
        .call("provide", &[operation, context])?;
    let request = match context.call(
        "get",
        &[&Value::from(
            r"Sylius\Resource\Context\Option\RequestOption",
        )],
    )? {
        Value::Null => Value::Null,
        object => object.call("request", &[])?,
    };
    if !operation.is_a(r"Sylius\Resource\Metadata\FactoryAwareOperationInterface")
        || !(match operation.call("getFactory", &[])? {
            Value::Null => Value::from(true),
            value => value,
        })
        .is_truthy()
    {
        return Ok(data);
    }
    data = this.get("factory")?.call("create", &[operation, context])?;
    (match request.clone() {
        Value::Null => Value::Null,
        object => object.get("attributes")?,
    })
    .call("set", &[&Value::from("data"), &data])?;
    Ok(data)
}
