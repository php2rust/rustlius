//! `ZoneCannotContainItselfValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AddressingBundle/Validator/Constraints/ZoneCannotContainItselfValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\AddressingBundle\Validator\Constraints\ZoneCannotContainItselfValidator";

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
    if value.is_null() {
        return Ok(Value::Null);
    }
    assert::is_instance_of(&[
        constraint,
        &Value::from(
            r"Sylius\Bundle\AddressingBundle\Validator\Constraints\ZoneCannotContainItself",
        ),
    ])?;
    for (_, zone_member) in value.pairs()? {
        let zone = zone_member.call("getBelongsTo", &[])?;
        if !same(&zone.call("getType", &[])?, &Value::from("zone")) {
            continue;
        }
        if same(
            &zone_member.call("getCode", &[])?,
            &zone.call("getCode", &[])?,
        ) {
            this.get("context")?
                .call("addViolation", &[&constraint.get("message")?])?;
        }
    }
    Ok(Value::Null)
}
