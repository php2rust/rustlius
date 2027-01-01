//! `LegacyContextFactory`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Twig/Context/LegacyContextFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\Twig\Context\LegacyContextFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\Twig\Context\Factory\ContextFactoryInterface"])
        .import(&[
            r"Sylius\Resource\Context\Context",
            r"Sylius\Resource\Metadata\Operation",
            r"Sylius\Resource\Twig\Context\Factory\ContextFactoryInterface",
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
    let mut twig_context = this
        .get("decorated")?
        .call("create", &[data, operation, context])?;
    let request_configuration = match context.call(
        "get",
        &[&Value::from(
            r"Sylius\Bundle\ResourceBundle\Context\Option\RequestConfigurationOption",
        )],
    )? {
        Value::Null => Value::Null,
        object => object.call("requestConfiguration", &[])?,
    };
    let metadata = match context.call(
        "get",
        &[&Value::from(
            r"Sylius\Resource\Context\Option\MetadataOption",
        )],
    )? {
        Value::Null => Value::Null,
        object => object.call("metadata", &[])?,
    };
    if !request_configuration.is_null() {
        php::assign(
            &mut twig_context,
            &[Some("configuration".into())],
            request_configuration.clone(),
        )?;
    }
    if !metadata.is_null() {
        php::assign(
            &mut twig_context,
            &[Some("metadata".into())],
            metadata.clone(),
        )?;
    }
    Ok(twig_context)
}
