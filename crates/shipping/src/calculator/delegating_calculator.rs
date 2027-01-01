//! `DelegatingCalculator`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Shipping/Calculator/DelegatingCalculator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Shipping\Calculator\DelegatingCalculator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Shipping\Calculator\DelegatingCalculatorInterface"])
        .import(&[
            r"Sylius\Component\Registry\ServiceRegistryInterface",
            r"Sylius\Component\Shipping\Model\ShipmentInterface",
        ])
        .property("private ServiceRegistryInterface $registry")
        .method(
            "__construct(ServiceRegistryInterface $registry)",
            constructor,
        )
        .method("calculate(ShipmentInterface $subject): int", calculate)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("registry", args[0].clone())?;
    Ok(Value::Null)
}

/// `calculate()`.
fn calculate(this: &Value, args: &[Value]) -> Outcome {
    let subject = &args[0];
    let method = subject.call("getMethod", &[])?;
    if method.is_null() {
        return Err(php::exception(
            r"Sylius\Component\Shipping\Calculator\UndefinedShippingMethodException",
            &[&Value::from(
                "Cannot calculate charge for shipment without a defined shipping method.",
            )],
        )?);
    }
    let calculator = this
        .get("registry")?
        .call("get", &[&method.call("getCalculator", &[])?])?;
    calculator.call(
        "calculate",
        &[subject, &method.call("getConfiguration", &[])?],
    )
}
