//! `PerChannelCustomerStatistics`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Customer/Statistics/PerChannelCustomerStatistics.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Customer\Statistics\PerChannelCustomerStatistics";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[r"Sylius\Component\Core\Model\ChannelInterface"])
        .property("private int $ordersCount")
        .property("private int $ordersValue")
        .property("private ChannelInterface $channel")
        .method(
            "__construct(int $ordersCount, int $ordersValue, ChannelInterface $channel)",
            constructor,
        )
        .getter("getOrdersCount(): int", "ordersCount")
        .getter("getOrdersValue(): int", "ordersValue")
        .getter("getChannel(): ChannelInterface", "channel")
        .method("getAverageOrderValue(): int", get_average_order_value)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("ordersCount", args[0].clone())?;
    this.set("ordersValue", args[1].clone())?;
    this.set("channel", args[2].clone())?;
    Ok(Value::Null)
}

/// `getAverageOrderValue()`.
fn get_average_order_value(this: &Value, _: &[Value]) -> Outcome {
    if same(&Value::from(0), &this.get("ordersCount")?) {
        return Ok(Value::from(0));
    }
    Ok(php::intval(&php::round(&[&ops::div(
        &this.get("ordersValue")?,
        &this.get("ordersCount")?,
    )?])?))
}
