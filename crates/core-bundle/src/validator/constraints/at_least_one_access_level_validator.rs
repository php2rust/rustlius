//! `AtLeastOneAccessLevelValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Validator/Constraints/AtLeastOneAccessLevelValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\Validator\Constraints\AtLeastOneAccessLevelValidator";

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
    if !constraint.is_a(r"Sylius\Bundle\CoreBundle\Validator\Constraints\AtLeastOneAccessLevel") {
        return Err(php::exception(
            r"Symfony\Component\Validator\Exception\UnexpectedTypeException",
            &[
                constraint,
                &Value::from(
                    r"Sylius\Bundle\CoreBundle\Validator\Constraints\AtLeastOneAccessLevel",
                ),
            ],
        )?);
    }
    if value.is_null() {
        return Ok(Value::Null);
    }
    if !value.is_a(r"Sylius\Component\Core\Model\AdminUserInterface") {
        return Err(php::exception(
            r"Symfony\Component\Validator\Exception\UnexpectedValueException",
            &[
                value,
                &Value::from(r"Sylius\Component\Core\Model\AdminUserInterface"),
            ],
        )?);
    }
    if value.call("hasAdministrationAccess", &[])?.is_truthy()
        || value.call("hasApiAccess", &[])?.is_truthy()
    {
        return Ok(Value::Null);
    }
    this.get("context")?
        .call("buildViolation", &[&constraint.get("message")?])?
        .call("atPath", &[&Value::from("administrationAccess")])?
        .call("addViolation", &[])?;
    Ok(Value::Null)
}
