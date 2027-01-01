//! `DifferentSourceTargetCurrencyValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CurrencyBundle/Validator/Constraints/DifferentSourceTargetCurrencyValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CurrencyBundle\Validator\Constraints\DifferentSourceTargetCurrencyValidator";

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
    assert::is_instance_of(&[
        constraint,
        &Value::from(
            r"Sylius\Bundle\CurrencyBundle\Validator\Constraints\DifferentSourceTargetCurrency",
        ),
    ])?;
    if !value.is_a(r"Sylius\Component\Currency\Model\ExchangeRateInterface") {
        return Err(php::exception(
            r"Symfony\Component\Validator\Exception\UnexpectedTypeException",
            &[
                value,
                &Value::from(r"Sylius\Component\Currency\Model\ExchangeRateInterface"),
            ],
        )?);
    }
    if same(
        &value.call("getSourceCurrency", &[])?,
        &value.call("getTargetCurrency", &[])?,
    ) {
        this.get("context")?
            .call("buildViolation", &[&constraint.get("message")?])?
            .call("addViolation", &[])?;
    }
    Ok(Value::Null)
}
