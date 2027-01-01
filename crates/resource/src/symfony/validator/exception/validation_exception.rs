//! `ValidationException`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Symfony/Validator/Exception/ValidationException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Symfony\Validator\Exception\ValidationException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).extends("RuntimeException").implements(&[r"Sylius\Resource\Symfony\Validator\Exception\ConstraintViolationListAwareExceptionInterface"])
.import(&["Exception", r"Symfony\Component\Validator\ConstraintViolationListInterface"])
.property("private ConstraintViolationListInterface $constraintViolationList")
.method("__construct(\
                 ConstraintViolationListInterface $constraintViolationList, string $message = \
                 '', int $code = 0, ?Exception $previous = null)", constructor)
.getter("getConstraintViolationList(): ConstraintViolationListInterface", "constraintViolationList")
.method("__toString(): string", to_string)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("constraintViolationList", args[0].clone())?;
    let message = &args[1];
    let code = &args[2];
    let previous = &args[3];
    this.call_of(
        "RuntimeException",
        "__construct",
        &[
            &match message.clone() {
                value if value.is_truthy() => value,
                _ => this.call("__toString", &[])?,
            },
            code,
            previous,
        ],
    )?;
    Ok(Value::Null)
}

/// `__toString()`.
fn to_string(this: &Value, _: &[Value]) -> Outcome {
    let mut message = "".into();
    for (_, violation) in this.get("constraintViolationList")?.pairs()? {
        if !same(&Value::from(""), &message) {
            message = php::concat(&[&message, &Value::from("\n")])?;
        }
        let property_path = violation.call("getPropertyPath", &[])?;
        if property_path.is_truthy() {
            message = php::concat(&[
                &message,
                &php::concat(&[&property_path, &Value::from(": ")])?,
            ])?;
        }
        message = php::concat(&[&message, &violation.call("getMessage", &[])?])?;
    }
    Ok(message)
}
