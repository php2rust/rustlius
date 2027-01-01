//! `DefaultCalculator`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Taxation/Calculator/DefaultCalculator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Taxation\Calculator\DefaultCalculator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Taxation\Calculator\CalculatorInterface"])
        .import(&[r"Sylius\Component\Taxation\Model\TaxRateInterface"])
        .method(
            "calculate(float $base, TaxRateInterface $rate): float",
            calculate,
        )
        .register();
}

/// `calculate()`.
fn calculate(_: &Value, args: &[Value]) -> Outcome {
    let base = &args[0];
    let rate = &args[1];
    if rate.call("isIncludedInPrice", &[])?.is_truthy() {
        return php::round(&[&ops::sub(
            base,
            &ops::div(
                base,
                &ops::add(&Value::from(1), &rate.call("getAmount", &[])?)?,
            )?,
        )?]);
    }
    php::round(&[&ops::mul(base, &rate.call("getAmount", &[])?)?])
}
