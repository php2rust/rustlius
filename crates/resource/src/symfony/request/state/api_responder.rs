//! `ApiResponder`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Symfony/Request/State/ApiResponder.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Symfony\Request\State\ApiResponder";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\State\ResponderInterface"])
        .import(&[
            r"Sylius\Resource\Context\Context",
            r"Sylius\Resource\Metadata\Operation",
            r"Sylius\Resource\Symfony\Response\HeadersInitiatorInterface",
            r"Symfony\Component\HttpFoundation\Response",
        ])
        .property("private HeadersInitiatorInterface $headersInitializer")
        .method(
            "__construct(HeadersInitiatorInterface $headersInitializer)",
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
    this.set("headersInitializer", args[0].clone())?;
    Ok(Value::Null)
}

/// `respond()`.
#[expect(clippy::useless_let_if_seq, reason = "the same steps as in PHP")]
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
    if request.is_null() {
        return Ok(Value::Null);
    }
    let is_valid = request.get("attributes")?.call(
        "getBoolean",
        &[&Value::from("is_valid"), &Value::from(true)],
    )?;
    assert::string(&[data, &Value::from("Data are not serialized but it should.")])?;
    let format = request.call("getRequestFormat", &[])?;
    let mime_type = request.call("getMimeType", &[&format])?;
    let headers = this
        .get("headersInitializer")?
        .call("initializeHeaders", &[&mime_type])?;
    let mut status = Value::from(200);
    if operation.is_a(r"Sylius\Resource\Metadata\CreateOperationInterface") {
        status = Value::from(201);
    }
    if operation.is_a(r"Sylius\Resource\Metadata\DeleteOperationInterface")
        || operation.is_a(r"Sylius\Resource\Metadata\UpdateOperationInterface")
    {
        status = Value::from(204);
    }
    construct(
        r"Symfony\Component\HttpFoundation\Response",
        &[
            data,
            &if is_valid.is_truthy() {
                status.clone()
            } else {
                Value::from(422)
            },
            &headers,
        ],
    )
}
