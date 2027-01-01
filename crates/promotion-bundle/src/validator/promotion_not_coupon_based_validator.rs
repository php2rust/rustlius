//! `PromotionNotCouponBasedValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PromotionBundle/Validator/PromotionNotCouponBasedValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PromotionBundle\Validator\PromotionNotCouponBasedValidator";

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
    if !constraint
        .is_a(r"Sylius\Bundle\PromotionBundle\Validator\Constraints\PromotionNotCouponBased")
    {
        return Err(php::exception(
            r"Symfony\Component\Validator\Exception\UnexpectedTypeException",
            &[
                constraint,
                &Value::from(
                    r"Sylius\Bundle\PromotionBundle\Validator\Constraints\PromotionNotCouponBased",
                ),
            ],
        )?);
    }
    if !value.is_a(r"Sylius\Component\Promotion\Model\PromotionCouponInterface") {
        return Err(php::exception(
            r"Symfony\Component\Validator\Exception\UnexpectedValueException",
            &[
                value,
                &Value::from(r"Sylius\Component\Promotion\Model\PromotionCouponInterface"),
            ],
        )?);
    }
    let promotion = value.call("getPromotion", &[])?;
    if promotion.is_null() {
        return Ok(Value::Null);
    }
    if !promotion.call("isCouponBased", &[])?.is_truthy() {
        this.get("context")?
            .call("buildViolation", &[&constraint.get("message")?])?
            .call("atPath", &[&Value::from("promotion")])?
            .call("addViolation", &[])?;
    }
    Ok(Value::Null)
}
