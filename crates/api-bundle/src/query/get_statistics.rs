//! `GetStatistics`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Query/GetStatistics.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Query\GetStatistics";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&["DatePeriod"])
        .property("private string $intervalType")
        .property("private DatePeriod $datePeriod")
        .property("private string $channelCode")
        .method(
            "__construct(string $intervalType, DatePeriod $datePeriod, string $channelCode)",
            constructor,
        )
        .getter("getIntervalType(): string", "intervalType")
        .getter("getDatePeriod(): DatePeriod", "datePeriod")
        .getter("getChannelCode(): string", "channelCode")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("intervalType", args[0].clone())?;
    this.set("datePeriod", args[1].clone())?;
    this.set("channelCode", args[2].clone())?;
    Ok(Value::Null)
}
