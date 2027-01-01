//! `ZoneMemberGroupValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AddressingBundle/Validator/Constraints/ZoneMemberGroupValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\AddressingBundle\Validator\Constraints\ZoneMemberGroupValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[r"Symfony\Component\Validator\Constraint"])
        .property("private readonly array $validationGroups")
        .method("__construct(array $validationGroups)", constructor)
        .method(
            "validate(mixed $value, Constraint $constraint): void",
            validate,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("validationGroups", args[0].clone())?;
    Ok(Value::Null)
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    if !constraint.is_a(r"Sylius\Bundle\AddressingBundle\Validator\Constraints\ZoneMemberGroup") {
        return Err(php::exception(
            r"Symfony\Component\Validator\Exception\UnexpectedTypeException",
            &[
                constraint,
                &Value::from(
                    r"Sylius\Bundle\AddressingBundle\Validator\Constraints\ZoneMemberGroup",
                ),
            ],
        )?);
    }
    if !value.is_a(r"Sylius\Component\Addressing\Model\ZoneMemberInterface") {
        return Err(php::exception(
            r"Symfony\Component\Validator\Exception\UnexpectedValueException",
            &[
                value,
                &Value::from(r"Sylius\Component\Addressing\Model\ZoneMemberInterface"),
            ],
        )?);
    }
    let groups =
        match this
            .get("validationGroups")?
            .item(&match value.call("getBelongsTo", &[])? {
                Value::Null => Value::Null,
                object => object.call("getType", &[])?,
            })? {
            Value::Null => constraint.get("groups")?,
            value => value,
        };
    let validator = this
        .get("context")?
        .call("getValidator", &[])?
        .call("inContext", &[&this.get("context")?])?;
    validator.call("validate", &[value, &Value::Null, &groups])?;
    Ok(Value::Null)
}
