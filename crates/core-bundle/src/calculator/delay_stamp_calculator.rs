//! `DelayStampCalculator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Calculator/DelayStampCalculator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Calculator\DelayStampCalculator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\CoreBundle\Calculator\DelayStampCalculatorInterface"])
        .import(&[
            "DateTimeInterface",
            r"Symfony\Component\Messenger\Stamp\DelayStamp",
        ])
        .method(
            "calculate(\
                 ?DateTimeInterface $currentTime, ?DateTimeInterface $targetTime): DelayStamp",
            calculate,
        )
        .register();
}

/// `calculate()`.
fn calculate(_: &Value, args: &[Value]) -> Outcome {
    let current_time = &args[0];
    let target_time = &args[1];
    if target_time.is_null() {
        return construct(
            r"Symfony\Component\Messenger\Stamp\DelayStamp",
            &[&Value::from(0)],
        );
    }
    let mut time_difference = ops::sub(
        &target_time.call("getTimestamp", &[])?,
        &current_time.call("getTimestamp", &[])?,
    )?;
    if ops::less(&time_difference, &Value::from(0)) {
        time_difference = Value::from(0);
    }
    construct(
        r"Symfony\Component\Messenger\Stamp\DelayStamp",
        &[&ops::mul(&time_difference, &Value::from(1000))?],
    )
}
