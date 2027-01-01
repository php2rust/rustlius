//! `Responder`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Symfony/Request/State/Responder.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Symfony\Request\State\Responder";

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
    let responder;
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
        return Ok(Value::Null);
    }
    let format = request.call("getRequestFormat", &[])?;
    if same(&Value::from("html"), &format) {
        if !this
            .get("locator")?
            .call("has", &[&Value::from("sylius.state_responder.html")])?
            .is_truthy()
        {
            return Err(php::exception(
                "LogicException",
                &[&php::sprintf(&[
                    &Value::from("Responder \"%s\" was not found but it should."),
                    &Value::from("sylius.state_responder.html"),
                ])?],
            )?);
        }
        responder = this
            .get("locator")?
            .call("get", &[&Value::from("sylius.state_responder.html")])?;
        return responder.call("respond", &[data, operation, context]);
    }
    if !this
        .get("locator")?
        .call("has", &[&Value::from("sylius.state_responder.api")])?
        .is_truthy()
    {
        return Err(php::exception(
            "LogicException",
            &[&php::sprintf(&[
                &Value::from("Responder \"%s\" was not found but it should."),
                &Value::from("sylius.state_responder.api"),
            ])?],
        )?);
    }
    responder = this
        .get("locator")?
        .call("get", &[&Value::from("sylius.state_responder.api")])?;
    responder.call("respond", &[data, operation, context])
}
