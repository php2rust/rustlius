//! `CatalogPromotionScopeTypeValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PromotionBundle/Validator/CatalogPromotionScopeTypeValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\PromotionBundle\Validator\CatalogPromotionScopeTypeValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[r"Symfony\Component\Validator\Constraint"])
        .property("private array $scopeTypes")
        .method("__construct(array $scopeTypes)", constructor)
        .method(
            "validate(mixed $value, Constraint $constraint): void",
            validate,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("scopeTypes", args[0].clone())?;
    Ok(Value::Null)
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    if !constraint
        .is_a(r"Sylius\Bundle\PromotionBundle\Validator\Constraints\CatalogPromotionScopeType")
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
    if !value.is_a(r"Sylius\Component\Promotion\Model\CatalogPromotionScopeInterface") {
        return Err(php::exception(
            r"Symfony\Component\Validator\Exception\UnexpectedTypeException",
            &[
                value,
                &Value::from(r"Sylius\Component\Promotion\Model\CatalogPromotionScopeInterface"),
            ],
        )?);
    }
    let type_ = value.call("getType", &[])?;
    if type_.is_null() || same(&Value::from(""), &type_) {
        return Ok(Value::Null);
    }
    if !php::in_array(&[&type_, &this.get("scopeTypes")?, &Value::from(true)])?.is_truthy() {
        this.get("context")?
            .call("buildViolation", &[&constraint.get("invalidTypeMessage")?])?
            .call(
                "setParameter",
                &[
                    &Value::from("{{ available_scope_types }}"),
                    &php::implode(&[&Value::from(", "), &this.get("scopeTypes")?])?,
                ],
            )?
            .call("atPath", &[&Value::from("type")])?
            .call("addViolation", &[])?;
    }
    Ok(Value::Null)
}
