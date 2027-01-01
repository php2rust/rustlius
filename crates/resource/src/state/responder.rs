//! `Responder`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/State/Responder.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\State\Responder";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\State\ResponderInterface"])
        .import(&[
            r"Psr\Container\ContainerInterface",
            r"Sylius\Resource\Context\Context",
            r"Sylius\Resource\Metadata\Operation",
        ])
        .property("private ContainerInterface $locator")
        .method("__construct(ContainerInterface $locator)", constructor)
        .method(
            "respond(mixed $data, Operation $operation, Context $context): mixed",
            respond,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("locator", args[0].clone())?;
    Ok(Value::Null)
}

/// `respond()`.
fn respond(this: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    let operation = &args[1];
    let context = &args[2];
    let responder = operation.call("getResponder", &[])?;
    if responder.is_null() {
        return Ok(Value::Null);
    }
    if php::is_callable(&[&responder])?.is_truthy() {
        return responder.run(&[data, operation, context]);
    }
    if !this.get("locator")?.call("has", &[&responder])?.is_truthy() {
        return Err(php::exception(
            "RuntimeException",
            &[&php::sprintf(&[
                &Value::from("Responder \"%s\" not found on operation \"%s\""),
                &responder,
                &match operation.call("getName", &[])? {
                    Value::Null => "".into(),
                    value => value,
                },
            ])?],
        )?);
    }
    let responder_instance = this.get("locator")?.call("get", &[&responder])?;
    assert::is_instance_of(&[
        &responder_instance,
        &Value::from(r"Sylius\Resource\State\ResponderInterface"),
    ])?;
    responder_instance.call("respond", &[data, operation, context])
}
