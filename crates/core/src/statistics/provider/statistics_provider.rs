//! `StatisticsProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Statistics/Provider/StatisticsProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Statistics\Provider\StatisticsProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Core\Statistics\Provider\StatisticsProviderInterface"])
        .import(&[
            "DatePeriod",
            r"Sylius\Component\Core\Model\ChannelInterface",
            r"Sylius\Component\Core\Statistics\ValueObject\Statistics",
        ])
        .property("private SalesStatisticsProviderInterface $salesProvider")
        .property(
            "private BusinessActivitySummaryProviderInterface $businessActivitySummaryProvider",
        )
        .method(
            "__construct(\
                 SalesStatisticsProviderInterface $salesProvider, \
                 BusinessActivitySummaryProviderInterface $businessActivitySummaryProvider)",
            constructor,
        )
        .method(
            "provide(\
                 string $intervalType, DatePeriod $datePeriod, ChannelInterface $channel): \
                 Statistics",
            provide,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("salesProvider", args[0].clone())?;
    this.set("businessActivitySummaryProvider", args[1].clone())?;
    Ok(Value::Null)
}

/// `provide()`.
fn provide(this: &Value, args: &[Value]) -> Outcome {
    let interval_type = &args[0];
    let date_period = &args[1];
    let channel = &args[2];
    let sales = this
        .get("salesProvider")?
        .call("provide", &[interval_type, date_period, channel])?;
    let business_activity_summary = this
        .get("businessActivitySummaryProvider")?
        .call("provide", &[date_period, channel])?;
    construct(
        r"Sylius\Component\Core\Statistics\ValueObject\Statistics",
        &[&sales, &business_activity_summary],
    )
}
