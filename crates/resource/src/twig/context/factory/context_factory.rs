//! `ContextFactory`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Twig/Context/Factory/ContextFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Twig\Context\Factory\ContextFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\Twig\Context\Factory\ContextFactoryInterface"])
        .import(&[
            r"Psr\Container\ContainerInterface",
            r"Sylius\Resource\Context\Context",
            r"Sylius\Resource\Metadata\Operation",
        ])
        .property("private ContainerInterface $locator")
        .method("__construct(ContainerInterface $locator)", constructor)
        .method(
            "create(mixed $data, Operation $operation, Context $context): array",
            create,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("locator", args[0].clone())?;
    Ok(Value::Null)
}

/// `create()`.
fn create(this: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    let operation = &args[1];
    let context = &args[2];
    let twig_context_factory;
    if !operation.is_a(r"Sylius\Resource\Metadata\HttpOperation")
        || ({
            twig_context_factory = operation.call("getTwigContextFactory", &[])?;
            twig_context_factory.clone()
        })
        .is_null()
    {
        return Ok(Value::from(PhpArray::new()));
    }
    if php::is_callable(&[&twig_context_factory])?.is_truthy() {
        return twig_context_factory.run(&[data, operation, context]);
    }
    if !this
        .get("locator")?
        .call("has", &[&twig_context_factory])?
        .is_truthy()
    {
        return Err(php::exception(
            "RuntimeException",
            &[&php::sprintf(&[
                &Value::from("Twig context factory \"%s\" not found on operation \"%s\""),
                &twig_context_factory,
                &match operation.call("getName", &[])? {
                    Value::Null => "".into(),
                    value => value,
                },
            ])?],
        )?);
    }
    let twig_context_factory_instance =
        this.get("locator")?.call("get", &[&twig_context_factory])?;
    assert::is_instance_of(&[
        &twig_context_factory_instance,
        &Value::from(r"Sylius\Resource\Twig\Context\Factory\ContextFactoryInterface"),
    ])?;
    twig_context_factory_instance.call("create", &[data, operation, context])
}
