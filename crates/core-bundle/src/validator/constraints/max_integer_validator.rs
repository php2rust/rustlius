//! `MaxIntegerValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Validator/Constraints/MaxIntegerValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Validator\Constraints\MaxIntegerValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[r"Symfony\Component\Validator\Constraint"])
        .property("private int $maxInt")
        .method("__construct(int $maxInt)", constructor)
        .method(
            "validate(mixed $value, Constraint $constraint): void",
            validate,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("maxInt", args[0].clone())?;
    Ok(Value::Null)
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    assert::is_instance_of(&[
        constraint,
        &Value::from(r"Sylius\Bundle\CoreBundle\Validator\Constraints\MaxInteger"),
    ])?;
    if !ops::less(value, &this.get("maxInt")?) {
        this.get("context")?
            .call("buildViolation", &[&constraint.get("message")?])?
            .call(
                "setParameter",
                &[
                    &Value::from("{{ compared_value }}"),
                    &php::strval(&this.get("maxInt")?)?,
                ],
            )?
            .call("addViolation", &[])?;
    }
    Ok(Value::Null)
}
