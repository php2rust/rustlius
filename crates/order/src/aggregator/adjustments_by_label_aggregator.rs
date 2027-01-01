//! `AdjustmentsByLabelAggregator`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Order/Aggregator/AdjustmentsByLabelAggregator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Order\Aggregator\AdjustmentsByLabelAggregator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Order\Aggregator\AdjustmentsAggregatorInterface"])
        .method("aggregate(iterable $adjustments): array", aggregate)
        .register();
}

/// `aggregate()`.
fn aggregate(_: &Value, args: &[Value]) -> Outcome {
    let adjustments = &args[0];
    let mut aggregated_adjustments = Value::from(PhpArray::new());
    for (_, adjustment) in adjustments.pairs()? {
        assert::is_instance_of(&[
            &adjustment,
            &Value::from(r"Sylius\Component\Order\Model\AdjustmentInterface"),
        ])?;
        if !aggregated_adjustments.has_item(&adjustment.call("getLabel", &[])?)? {
            php::assign(
                &mut aggregated_adjustments,
                &[Some(adjustment.call("getLabel", &[])?)],
                Value::from(0),
            )?;
        }
        {
            let value = ops::add(
                &aggregated_adjustments.item(&adjustment.call("getLabel", &[])?)?,
                &adjustment.call("getAmount", &[])?,
            )?;
            php::assign(
                &mut aggregated_adjustments,
                &[Some(adjustment.call("getLabel", &[])?)],
                value,
            )?;
        }
    }
    Ok(aggregated_adjustments)
}
