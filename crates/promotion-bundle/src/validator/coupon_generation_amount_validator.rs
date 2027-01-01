//! `CouponGenerationAmountValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PromotionBundle/Validator/CouponGenerationAmountValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PromotionBundle\Validator\CouponGenerationAmountValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[
            r"Sylius\Component\Promotion\Generator\GenerationPolicyInterface",
            r"Symfony\Component\Validator\Constraint",
        ])
        .property("private GenerationPolicyInterface $generationPolicy")
        .method(
            "__construct(GenerationPolicyInterface $generationPolicy)",
            constructor,
        )
        .method(
            "validate(mixed $value, Constraint $constraint): void",
            validate,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("generationPolicy", args[0].clone())?;
    Ok(Value::Null)
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    if value.call("getCodeLength", &[])?.is_null() || value.call("getAmount", &[])?.is_null() {
        return Ok(Value::Null);
    }
    assert::is_instance_of(&[
        value,
        &Value::from(
            r"Sylius\Component\Promotion\Generator\ReadablePromotionCouponGeneratorInstructionInterface",
        ),
    ])?;
    assert::is_instance_of(&[
        constraint,
        &Value::from(
            r"Sylius\Bundle\PromotionBundle\Validator\Constraints\CouponPossibleGenerationAmount",
        ),
    ])?;
    if !this
        .get("generationPolicy")?
        .call("isGenerationPossible", &[value])?
        .is_truthy()
    {
        this.get("context")?.call("addViolation", &[&constraint.get("message")?, &Value::from(php_array!["%expectedAmount%" => value.call("getAmount", &[])?, "%codeLength%" => value.call("getCodeLength", &[])?, "%possibleAmount%" => this.get("generationPolicy")?.call("getPossibleGenerationAmount", &[value])?])])?;
    }
    Ok(Value::Null)
}
