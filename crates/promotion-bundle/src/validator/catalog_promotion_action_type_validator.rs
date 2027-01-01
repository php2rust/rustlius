//! `CatalogPromotionActionTypeValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PromotionBundle/Validator/CatalogPromotionActionTypeValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\PromotionBundle\Validator\CatalogPromotionActionTypeValidator";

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
    if !constraint
        .is_a(r"Sylius\Bundle\PromotionBundle\Validator\Constraints\CatalogPromotionActionType")
    {
        return Err(php::exception(
            r"Symfony\Component\Validator\Exception\UnexpectedTypeException",
            &[
                constraint,
                &Value::from(
                    r"Sylius\Bundle\PromotionBundle\Validator\Constraints\CatalogPromotionScopeType",
                ),
            ],
        )?);
    }
    if !value.is_a(r"Sylius\Component\Promotion\Model\CatalogPromotionActionInterface") {
        return Err(php::exception(
            r"Symfony\Component\Validator\Exception\UnexpectedTypeException",
            &[
                value,
                &Value::from(r"Sylius\Component\Promotion\Model\CatalogPromotionActionInterface"),
            ],
        )?);
    }
    let type_ = value.call("getType", &[])?;
    if type_.is_null() || same(&Value::from(""), &type_) {
        return Ok(Value::Null);
    }
    if !php::in_array(&[&type_, &this.get("actionTypes")?, &Value::from(true)])?.is_truthy() {
        this.get("context")?
            .call("buildViolation", &[&constraint.get("invalidTypeMessage")?])?
            .call(
                "setParameter",
                &[
                    &Value::from("{{ available_action_types }}"),
                    &php::implode(&[&Value::from(", "), &this.get("actionTypes")?])?,
                ],
            )?
            .call("atPath", &[&Value::from("type")])?
            .call("addViolation", &[])?;
    }
    Ok(Value::Null)
}
