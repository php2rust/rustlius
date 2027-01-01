//! `DayBasedOrdersCountProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Statistics/Provider/OrdersCount/DayBasedOrdersCountProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Component\Core\Statistics\Provider\OrdersCount\DayBasedOrdersCountProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Core\Statistics\Provider\OrdersCount\OrdersCountProviderInterface",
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
            "private getAmountForDate(array $amounts, DateTimeInterface $date): int",
            get_amount_for_date,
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
    let amounts = this.get("orderRepository")?.call("countGroupedPaidForChannelInPeriod", &[channel, &period.call("getStartDate", &[])?, &period.call("getEndDate", &[])?, &Value::from(php_array!["year" => "YEAR(o.checkoutCompletedAt) AS year", "month" => "MONTH(o.checkoutCompletedAt) AS month", "day" => "DAY(o.checkoutCompletedAt) AS day"])])?;
    let mut result = Value::from(PhpArray::new());
    for (_, date) in period.pairs()? {
        php::assign(
            &mut result,
            &[None],
            Value::from(
                php_array!["period" => date.clone(), "paidOrdersCount" => this.call("getAmountForDate", &[&amounts, &date])?],
            ),
        )?;
    }
    Ok(result)
}

/// `getAmountForDate()`.
fn get_amount_for_date(_: &Value, args: &[Value]) -> Outcome {
    let amounts = &args[0];
    let date = &args[1];
    let formatted_period_date = date.call("format", &[&Value::from("Y-n-j")])?;
    for (_, entry) in amounts.pairs()? {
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
            return Ok(php::intval(&entry.item(&Value::from("paid_orders_count"))?));
        }
    }
    Ok(Value::from(0))
}
