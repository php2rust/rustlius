//! `Provider`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/State/Provider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\State\Provider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\State\ProviderInterface"])
        .import(&[
            r"Psr\Container\ContainerInterface",
            r"Sylius\Resource\Context\Context",
            r"Sylius\Resource\Metadata\Operation",
        ])
        .property("private ContainerInterface $locator")
        .method("__construct(ContainerInterface $locator)", constructor)
        .method(
            "provide(Operation $operation, Context $context): object|array|null",
            provide,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("locator", args[0].clone())?;
    Ok(Value::Null)
}

/// `provide()`.
fn provide(this: &Value, args: &[Value]) -> Outcome {
    let operation = &args[0];
    let context = &args[1];
    let provider = operation.call("getProvider", &[])?;
    if provider.is_null() {
        return Ok(Value::Null);
    }
    if php::is_callable(&[&provider])?.is_truthy() {
        return provider.run(&[operation, context]);
    }
    if !this.get("locator")?.call("has", &[&provider])?.is_truthy() {
        return Err(php::exception(
            "RuntimeException",
            &[&php::sprintf(&[
                &Value::from("Provider \"%s\" not found on operation \"%s\""),
                &provider,
                &match operation.call("getName", &[])? {
                    Value::Null => "".into(),
                    value => value,
                },
            ])?],
        )?);
    }
    let provider_instance = this.get("locator")?.call("get", &[&provider])?;
    assert::is_instance_of(&[
        &provider_instance,
        &Value::from(r"Sylius\Resource\State\ProviderInterface"),
    ])?;
    provider_instance.call("provide", &[operation, context])
}
