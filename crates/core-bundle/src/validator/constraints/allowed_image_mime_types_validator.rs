//! `AllowedImageMimeTypesValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Validator/Constraints/AllowedImageMimeTypesValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\Validator\Constraints\AllowedImageMimeTypesValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[r"Symfony\Component\Validator\Constraint"])
        .property("private readonly array $allowedMimeTypes")
        .method("__construct(array $allowedMimeTypes)", constructor)
        .method(
            "validate(mixed $value, Constraint $constraint): void",
            validate,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("allowedMimeTypes", args[0].clone())?;
    Ok(Value::Null)
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    if value.is_null() {
        return Ok(Value::Null);
    }
    assert::is_instance_of(&[
        value,
        &Value::from(r"Symfony\Component\HttpFoundation\File\File"),
    ])?;
    assert::is_instance_of(&[
        constraint,
        &Value::from(r"Sylius\Bundle\CoreBundle\Validator\Constraints\AllowedImageMimeTypes"),
    ])?;
    if value.is_a(r"Symfony\Component\HttpFoundation\File\UploadedFile")
        && !value.call("isValid", &[])?.is_truthy()
    {
        return Ok(Value::Null);
    }
    if !php::in_array(&[
        &value.call("getMimeType", &[])?,
        &this.get("allowedMimeTypes")?,
        &Value::from(true),
    ])?
    .is_truthy()
    {
        this.get("context")?.call("buildViolation", &[&constraint.get("message")?, &Value::from(php_array!["%types%" => php::implode(&[&Value::from(", "), &this.get("allowedMimeTypes")?])?])])?.call("addViolation", &[])?;
    }
    Ok(Value::Null)
}
