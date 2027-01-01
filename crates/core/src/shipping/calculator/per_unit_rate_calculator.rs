//! `PerUnitRateCalculator`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Shipping/Calculator/PerUnitRateCalculator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Shipping\Calculator\PerUnitRateCalculator";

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
    assert::is_instance_of(&[
        subject,
        &Value::from(r"Sylius\Component\Core\Model\ShipmentInterface"),
    ])?;
    let channel_code = subject
        .call("getOrder", &[])?
        .call("getChannel", &[])?
        .call("getCode", &[])?;
    if !configuration.has_item(&channel_code)? {
        return Err(php::exception(
            r"Sylius\Component\Core\Exception\MissingChannelConfigurationException",
            &[&php::sprintf(&[
                &Value::from("Channel %s has no amount defined for shipping method %s"),
                &subject
                    .call("getOrder", &[])?
                    .call("getChannel", &[])?
                    .call("getName", &[])?,
                &subject.call("getMethod", &[])?.call("getName", &[])?,
            ])?],
        )?);
    }
    Ok(php::intval(&ops::mul(
        &configuration
            .item(&channel_code)?
            .item(&Value::from("amount"))?,
        &subject.call("getShippingUnitCount", &[])?,
    )?))
}

/// `getType()`.
fn get_type(_: &Value, _: &[Value]) -> Outcome {
    Ok("per_unit_rate".into())
}
