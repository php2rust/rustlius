//! `DayBasedOrdersTotalProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Statistics/Provider/OrdersTotals/DayBasedOrdersTotalProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Component\Core\Statistics\Provider\OrdersTotals\DayBasedOrdersTotalProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Core\Statistics\Provider\OrdersTotals\OrdersTotalsProviderInterface",
            r"Sylius\Component\Core\Statistics\Provider\SalesProviderInterface",
        ])
        .import(&[
            "DatePeriod",
            "DateTimeInterface",
            r"Sylius\Component\Core\Model\ChannelInterface",
            r"Sylius\Component\Core\Repository\OrderRepositoryInterface",
        ])
        .property("private OrderRepositoryInterface $orderRepository")
        .method(
            "__construct(OrderRepositoryInterface $orderRepository)",
            constructor,
        )
        .method(
            "provideForPeriodInChannel(DatePeriod $period, ChannelInterface $channel): array",
            provide_for_period_in_channel,
        )
        .method(
            "private getTotalForDate(array $totals, DateTimeInterface $date): int",
            get_total_for_date,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("orderRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `provideForPeriodInChannel()`.
fn provide_for_period_in_channel(this: &Value, args: &[Value]) -> Outcome {
    let period = &args[0];
    let channel = &args[1];
    let totals = this.get("orderRepository")?.call("getGroupedTotalPaidSalesForChannelInPeriod", &[channel, &period.call("getStartDate", &[])?, &period.call("getEndDate", &[])?, &Value::from(php_array!["year" => "YEAR(o.checkoutCompletedAt) AS year", "month" => "MONTH(o.checkoutCompletedAt) AS month", "day" => "DAY(o.checkoutCompletedAt) AS day"])])?;
    let mut result = Value::from(PhpArray::new());
    for (_, date) in period.pairs()? {
        php::assign(
            &mut result,
            &[None],
            Value::from(
                php_array!["period" => date.clone(), "total" => this.call("getTotalForDate", &[&totals, &date])?],
            ),
        )?;
    }
    Ok(result)
}

/// `getTotalForDate()`.
fn get_total_for_date(_: &Value, args: &[Value]) -> Outcome {
    let totals = &args[0];
    let date = &args[1];
    let formatted_period_date = date.call("format", &[&Value::from("Y-n-j")])?;
    for (_, entry) in totals.pairs()? {
        if same(
            &formatted_period_date,
            &php::concat(&[
                &entry.item(&Value::from("year"))?,
                &Value::from("-"),
                &entry.item(&Value::from("month"))?,
                &Value::from("-"),
                &entry.item(&Value::from("day"))?,
            ])?,
        ) {
            return Ok(php::intval(&entry.item(&Value::from("total"))?));
        }
    }
    Ok(Value::from(0))
}
