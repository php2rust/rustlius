//! `ComparisonOperatorExistsValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PromotionBundle/Validator/ComparisonOperatorExistsValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\PromotionBundle\Validator\ComparisonOperatorExistsValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[
            r"Sylius\Component\Promotion\Checker\Comparison\ComparisonOperatorMatcherInterface",
            r"Symfony\Component\Validator\Constraint",
        ])
        .property("private ComparisonOperatorMatcherInterface $comparisonOperatorMatcher")
        .method(
            "__construct(ComparisonOperatorMatcherInterface $comparisonOperatorMatcher)",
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
    this.set("comparisonOperatorMatcher", args[0].clone())?;
    Ok(Value::Null)
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    if !constraint
        .is_a(r"Sylius\Bundle\PromotionBundle\Validator\Constraints\ComparisonOperatorExists")
    {
        return Err(php::exception(
            r"Symfony\Component\Validator\Exception\UnexpectedTypeException",
            &[
                constraint,
                &Value::from(
                    r"Sylius\Bundle\PromotionBundle\Validator\Constraints\ComparisonOperatorExists",
                ),
            ],
        )?);
    }
    if value.is_null() || same(&Value::from(""), value) {
        return Ok(Value::Null);
    }
    let available_comparison_operators = this
        .get("comparisonOperatorMatcher")?
        .call("getAvailableComparisonOperators", &[])?;
    if php::in_array(&[value, &available_comparison_operators, &Value::from(true)])?.is_truthy() {
        return Ok(Value::Null);
    }
    this.get("context")?
        .call("buildViolation", &[&constraint.get("message")?])?
        .call(
            "setParameter",
            &[
                &Value::from("{{ available_comparison_operators }}"),
                &php::implode(&[&Value::from(", "), &available_comparison_operators])?,
            ],
        )?
        .call("addViolation", &[])?;
    Ok(Value::Null)
}
