//! `PromotionRuleTypeValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PromotionBundle/Validator/PromotionRuleTypeValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PromotionBundle\Validator\PromotionRuleTypeValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[r"Symfony\Component\Validator\Constraint"])
        .property("private array $ruleTypes")
        .method("__construct(array $ruleTypes)", constructor)
        .method(
            "validate(mixed $value, Constraint $constraint): void",
            validate,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("ruleTypes", args[0].clone())?;
    Ok(Value::Null)
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    if !constraint.is_a(r"Sylius\Bundle\PromotionBundle\Validator\Constraints\PromotionRuleType") {
        return Err(php::exception(
            r"Symfony\Component\Validator\Exception\UnexpectedTypeException",
            &[
                constraint,
                &Value::from(
                    r"Sylius\Bundle\PromotionBundle\Validator\Constraints\PromotionRuleType",
                ),
            ],
        )?);
    }
    if !value.is_a(r"Sylius\Component\Promotion\Model\PromotionRuleInterface") {
        return Err(php::exception(
            r"Symfony\Component\Validator\Exception\UnexpectedValueException",
            &[
                value,
                &Value::from(r"Sylius\Component\Promotion\Model\PromotionRuleInterface"),
            ],
        )?);
    }
    if !php::array_key_exists(&[&value.call("getType", &[])?, &this.get("ruleTypes")?])?.is_truthy()
    {
        this.get("context")?
            .call("buildViolation", &[&constraint.get("invalidTypeMessage")?])?
            .call(
                "setParameter",
                &[
                    &Value::from("{{ available_rule_types }}"),
                    &php::implode(&[
                        &Value::from(", "),
                        &php::array_keys(&[&this.get("ruleTypes")?])?,
                    ])?,
                ],
            )?
            .call("atPath", &[&Value::from("type")])?
            .call("addViolation", &[])?;
    }
    Ok(Value::Null)
}
