//! `TwigResponder`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Symfony/Request/State/TwigResponder.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Symfony\Request\State\TwigResponder";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\State\ResponderInterface"])
        .import(&[
            r"Sylius\Resource\Context\Context",
            r"Sylius\Resource\Metadata\Operation",
            r"Sylius\Resource\Symfony\Routing\RedirectHandlerInterface",
            r"Sylius\Resource\Twig\Context\Factory\ContextFactoryInterface",
            r"Symfony\Component\HttpFoundation\Response",
            r"Twig\Environment",
        ])
        .property("private RedirectHandlerInterface $redirectHandler")
        .property("private ContextFactoryInterface $contextFactory")
        .property("private ?Environment $twig")
        .method(
            "__construct(\
                 RedirectHandlerInterface $redirectHandler, ContextFactoryInterface \
                 $contextFactory, ?Environment $twig)",
            constructor,
        )
        .method(
            "respond(mixed $data, Operation $operation, Context $context): ?Response",
            respond,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("redirectHandler", args[0].clone())?;
    this.set("contextFactory", args[1].clone())?;
    this.set("twig", args[2].clone())?;
    Ok(Value::Null)
}

/// `respond()`.
fn respond(this: &Value, args: &[Value]) -> Outcome {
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
    if this.get("twig")?.is_null() {
        return Err(php::exception(
            "LogicException",
            &[&Value::from(
                "You can not use the \"Twig\" if it is not available. Try running \"composer \
                 require twig\".",
            )],
        )?);
    }
    if request.is_null() {
        return Ok(Value::Null);
    }
    let is_valid = request.get("attributes")?.call(
        "getBoolean",
        &[&Value::from("is_valid"), &Value::from(true)],
    )?;
    if operation.is_a(r"Sylius\Resource\Metadata\DeleteOperationInterface")
        && operation.is_a(r"Sylius\Resource\Metadata\HttpOperation")
    {
        return this
            .get("redirectHandler")?
            .call("redirectToResource", &[data, operation, &request]);
    }
    if is_valid.is_truthy()
        && !request.call("isMethodSafe", &[])?.is_truthy()
        && operation.is_a(r"Sylius\Resource\Metadata\HttpOperation")
        && (operation.is_a(r"Sylius\Resource\Metadata\UpdateOperationInterface")
            || operation.is_a(r"Sylius\Resource\Metadata\CreateOperationInterface"))
    {
        return this
            .get("redirectHandler")?
            .call("redirectToResource", &[data, operation, &request]);
    }
    let rendered = this.get("twig")?.call(
        "render",
        &[
            &match operation.call("getTemplate", &[])? {
                Value::Null => "".into(),
                value => value,
            },
            &this
                .get("contextFactory")?
                .call("create", &[data, operation, context])?,
        ],
    )?;
    construct(
        r"Symfony\Component\HttpFoundation\Response",
        &[
            &rendered,
            &if request.call("isMethodSafe", &[])?.is_truthy() || is_valid.is_truthy() {
                Value::from(200)
            } else {
                Value::from(422)
            },
        ],
    )
}
