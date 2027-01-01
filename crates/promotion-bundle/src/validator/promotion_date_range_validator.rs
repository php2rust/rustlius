//! `PromotionDateRangeValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PromotionBundle/Validator/PromotionDateRangeValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PromotionBundle\Validator\PromotionDateRangeValidator";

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
        value,
        &Value::from(r"Sylius\Component\Promotion\Model\PromotionInterface"),
    ])?;
    assert::is_instance_of(&[
        constraint,
        &Value::from(r"Sylius\Bundle\PromotionBundle\Validator\Constraints\PromotionDateRange"),
    ])?;
    if value.call("getStartsAt", &[])?.is_null() || value.call("getEndsAt", &[])?.is_null() {
        return Ok(Value::Null);
    }
    if ops::less(
        &value.call("getEndsAt", &[])?.call("getTimestamp", &[])?,
        &value.call("getStartsAt", &[])?.call("getTimestamp", &[])?,
    ) {
        this.get("context")?
            .call("buildViolation", &[&constraint.get("message")?])?
            .call("atPath", &[&Value::from("endsAt")])?
            .call("addViolation", &[])?;
    }
    Ok(Value::Null)
}
