//! `UniqueCurrencyPairValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CurrencyBundle/Validator/Constraints/UniqueCurrencyPairValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CurrencyBundle\Validator\Constraints\UniqueCurrencyPairValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[
            r"Sylius\Component\Currency\Model\CurrencyInterface",
            r"Sylius\Component\Currency\Repository\ExchangeRateRepositoryInterface",
            r"Symfony\Component\Validator\Constraint",
        ])
        .property("private ExchangeRateRepositoryInterface $exchangeRateRepository")
        .method(
            "__construct(ExchangeRateRepositoryInterface $exchangeRateRepository)",
            constructor,
        )
        .method(
            "validate(mixed $value, Constraint $constraint): void",
            validate,
        )
        .method(
            "private isCurrencyPairUnique(\
                 CurrencyInterface $baseCurrency, CurrencyInterface $targetCurrency): bool",
            is_currency_pair_unique,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("exchangeRateRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    assert::is_instance_of(&[
        constraint,
        &Value::from(r"Sylius\Bundle\CurrencyBundle\Validator\Constraints\UniqueCurrencyPair"),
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
    if !value.call("getId", &[])?.is_null() {
        return Ok(Value::Null);
    }
    if value.call("getSourceCurrency", &[])?.is_null()
        || value.call("getTargetCurrency", &[])?.is_null()
    {
        return Ok(Value::Null);
    }
    if !this
        .call(
            "isCurrencyPairUnique",
            &[
                &value.call("getSourceCurrency", &[])?,
                &value.call("getTargetCurrency", &[])?,
            ],
        )?
        .is_truthy()
    {
        this.get("context")?
            .call("buildViolation", &[&constraint.get("message")?])?
            .call("addViolation", &[])?;
    }
    Ok(Value::Null)
}

/// `isCurrencyPairUnique()`.
fn is_currency_pair_unique(this: &Value, args: &[Value]) -> Outcome {
    let base_currency = &args[0];
    let target_currency = &args[1];
    let exchange_rate = this.get("exchangeRateRepository")?.call(
        "findOneWithCurrencyPair",
        &[
            &base_currency.call("getCode", &[])?,
            &target_currency.call("getCode", &[])?,
        ],
    )?;
    Ok(Value::from(exchange_rate.is_null()))
}
