//! `DelegatingCalculator`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Taxation/Calculator/DelegatingCalculator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Taxation\Calculator\DelegatingCalculator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Taxation\Calculator\CalculatorInterface"])
        .import(&[
            r"Sylius\Component\Registry\ServiceRegistryInterface",
            r"Sylius\Component\Taxation\Model\TaxRateInterface",
        ])
        .property("private ServiceRegistryInterface $calculatorsRegistry")
        .method(
            "__construct(ServiceRegistryInterface $calculatorsRegistry)",
            constructor,
        )
        .method(
            "calculate(float $base, TaxRateInterface $rate): float",
            calculate,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("calculatorsRegistry", args[0].clone())?;
    Ok(Value::Null)
}

/// `calculate()`.
fn calculate(this: &Value, args: &[Value]) -> Outcome {
    let base = &args[0];
    let rate = &args[1];
    let calculator = this
        .get("calculatorsRegistry")?
        .call("get", &[&rate.call("getCalculator", &[])?])?;
    calculator.call("calculate", &[base, rate])
}
