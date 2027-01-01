//! `DeserializeProvider`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Symfony/Serializer/State/DeserializeProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Symfony\Serializer\State\DeserializeProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\State\ProviderInterface"])
        .import(&[
            r"Sylius\Resource\Context\Context",
            r"Sylius\Resource\Metadata\Operation",
            r"Sylius\Resource\State\ProviderInterface",
            r"Symfony\Component\Serializer\SerializerInterface",
        ])
        .property("private ProviderInterface $decorated")
        .property("private ?SerializerInterface $serializer")
        .method(
            "__construct(ProviderInterface $decorated, ?SerializerInterface $serializer)",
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
    this.set("serializer", args[1].clone())?;
    Ok(Value::Null)
}

/// `provide()`.
fn provide(this: &Value, args: &[Value]) -> Outcome {
    let operation = &args[0];
    let context = &args[1];
    let data = this
        .get("decorated")?
        .call("provide", &[operation, context])?;
    if !operation.is_a(r"Sylius\Resource\Metadata\HttpOperation") {
        return Ok(data);
    }
    let request = match context.call(
        "get",
        &[&Value::from(
            r"Sylius\Resource\Context\Option\RequestOption",
        )],
    )? {
        Value::Null => Value::Null,
        object => object.call("request", &[])?,
    };
    if !request.is_truthy() {
        return Ok(data);
    }
    if !(match operation.call("canDeserialize", &[])? {
        Value::Null => Value::from(true),
        value => value,
    })
    .is_truthy()
    {
        return Ok(data);
    }
    let resource_class = match operation.call("getResource", &[])? {
        Value::Null => Value::Null,
        object => object.call("getClass", &[])?,
    };
    let format = request.call("getRequestFormat", &[])?;
    if resource_class.is_null()
        || same(&Value::from("html"), &format)
        || request.call("isMethodSafe", &[])?.is_truthy()
        || operation.is_a(r"Sylius\Resource\Metadata\DeleteOperationInterface")
    {
        return Ok(data);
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
    let mut denormalization_context = match operation.call("getDenormalizationContext", &[])? {
        Value::Null => Value::from(PhpArray::new()),
        value => value,
    };
    let method = request.call("getMethod", &[])?;
    if !data.is_null()
        && php::in_array(&[&method, &Value::from(php_array!["POST", "PATCH", "PUT"])])?.is_truthy()
    {
        php::assign(
            &mut denormalization_context,
            &[Some("object_to_populate".into())],
            data.clone(),
        )?;
    }
    this.get("serializer")?.call(
        "deserialize",
        &[
            &request.call("getContent", &[])?,
            &resource_class,
            &format,
            &denormalization_context,
        ],
    )
}
