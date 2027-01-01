//! `RequestContextFactory`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Twig/Context/Factory/RequestContextFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Twig\Context\Factory\RequestContextFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\Twig\Context\Factory\ContextFactoryInterface"])
        .import(&[
            r"Sylius\Resource\Context\Context",
            r"Sylius\Resource\Metadata\Operation",
        ])
        .property("private ContextFactoryInterface $decorated")
        .method(
            "__construct(ContextFactoryInterface $decorated)",
            constructor,
        )
        .method(
            "create(mixed $data, Operation $operation, Context $context): array",
            create,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("decorated", args[0].clone())?;
    Ok(Value::Null)
}

/// `create()`.
fn create(this: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    let operation = &args[1];
    let context = &args[2];
    let twig_context = this
        .get("decorated")?
        .call("create", &[data, operation, context])?;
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
        return Ok(twig_context);
    }
    let form = request
        .get("attributes")?
        .call("get", &[&Value::from("form")])?;
    if form.is_null() {
        return Ok(twig_context);
    }
    php::array_merge(&[
        &twig_context,
        &Value::from(php_array!["form" => form.call("createView", &[])?]),
    ])
}
