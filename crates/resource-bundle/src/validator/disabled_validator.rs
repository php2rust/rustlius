//! `DisabledValidator`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Validator/DisabledValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\Validator\DisabledValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[r"Symfony\Component\Validator\Constraint"])
        .method(
            "validate(mixed $value, Constraint $constraint): void",
            validate,
        )
        .register();
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    assert::is_instance_of(&[
        constraint,
        &Value::from(r"Sylius\Bundle\ResourceBundle\Validator\Constraints\Disabled"),
    ])?;
    if value.is_null() {
        return Ok(Value::Null);
    }
    if !value.is_a(r"Sylius\Resource\Model\ToggleableInterface") {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from("\"%s\" validates \"%s\" instances only"),
                &Value::from(r"Sylius\Bundle\ResourceBundle\Validator\DisabledValidator"),
                &Value::from(r"Sylius\Resource\Model\ToggleableInterface"),
            ])?],
        )?);
    }
    if value.call("isEnabled", &[])?.is_truthy() {
        this.get("context")?
            .call("addViolation", &[&constraint.get("message")?])?;
    }
    Ok(Value::Null)
}
