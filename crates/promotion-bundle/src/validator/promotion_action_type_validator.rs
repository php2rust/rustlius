//! `PromotionActionTypeValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PromotionBundle/Validator/PromotionActionTypeValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PromotionBundle\Validator\PromotionActionTypeValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[r"Symfony\Component\Validator\Constraint"])
        .property("private array $actionTypes")
        .method("__construct(array $actionTypes)", constructor)
        .method(
            "validate(mixed $value, Constraint $constraint): void",
            validate,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("actionTypes", args[0].clone())?;
    Ok(Value::Null)
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    if !constraint.is_a(r"Sylius\Bundle\PromotionBundle\Validator\Constraints\PromotionActionType")
    {
        return Err(php::exception(
            r"Symfony\Component\Validator\Exception\UnexpectedTypeException",
            &[
                constraint,
                &Value::from(
                    r"Sylius\Bundle\PromotionBundle\Validator\Constraints\PromotionActionType",
                ),
            ],
        )?);
    }
    if !value.is_a(r"Sylius\Component\Promotion\Model\PromotionActionInterface") {
        return Err(php::exception(
            r"Symfony\Component\Validator\Exception\UnexpectedValueException",
            &[
                value,
                &Value::from(r"Sylius\Component\Promotion\Model\PromotionActionInterface"),
            ],
        )?);
    }
    if !php::array_key_exists(&[&value.call("getType", &[])?, &this.get("actionTypes")?])?
        .is_truthy()
    {
        this.get("context")?
            .call("buildViolation", &[&constraint.get("invalidTypeMessage")?])?
            .call(
                "setParameter",
                &[
                    &Value::from("{{ available_action_types }}"),
                    &php::implode(&[
                        &Value::from(", "),
                        &php::array_keys(&[&this.get("actionTypes")?])?,
                    ])?,
                ],
            )?
            .call("atPath", &[&Value::from("type")])?
            .call("addViolation", &[])?;
    }
    Ok(Value::Null)
}
