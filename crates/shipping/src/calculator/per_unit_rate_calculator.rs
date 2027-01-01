//! `PerUnitRateCalculator`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Shipping/Calculator/PerUnitRateCalculator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Shipping\Calculator\PerUnitRateCalculator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Shipping\Calculator\CalculatorInterface"])
        .import(&[r"Sylius\Component\Shipping\Model\ShipmentInterface"])
        .method(
            "calculate(ShipmentInterface $subject, array $configuration): int",
            calculate,
        )
        .method("getType(): string", get_type)
        .register();
}

/// `calculate()`.
fn calculate(_: &Value, args: &[Value]) -> Outcome {
    let subject = &args[0];
    let configuration = &args[1];
    Ok(php::intval(&ops::mul(
        &configuration.item(&Value::from("amount"))?,
        &subject.call("getShippingUnitCount", &[])?,
    )?))
}

/// `getType()`.
fn get_type(_: &Value, _: &[Value]) -> Outcome {
    Ok("per_unit_rate".into())
}
