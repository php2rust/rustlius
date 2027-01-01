//! `AggregateAdjustmentsExtension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/OrderBundle/Twig/AggregateAdjustmentsExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\OrderBundle\Twig\AggregateAdjustmentsExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Twig\Extension\AbstractExtension")
        .import(&[r"Sylius\Component\Order\Aggregator\AdjustmentsAggregatorInterface"])
        .property("private AdjustmentsAggregatorInterface $adjustmentsAggregator")
        .method(
            "__construct(AdjustmentsAggregatorInterface $adjustmentsAggregator)",
            constructor,
        )
        .method("getFunctions(): array", get_functions)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("adjustmentsAggregator", args[0].clone())?;
    Ok(Value::Null)
}

/// `getFunctions()`.
fn get_functions(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![construct(
        r"Twig\TwigFunction",
        &[
            &Value::from("sylius_aggregate_adjustments"),
            &Value::from(php_array![this.get("adjustmentsAggregator")?, "aggregate"])
        ]
    )?]))
}
