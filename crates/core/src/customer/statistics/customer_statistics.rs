//! `CustomerStatistics`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Customer/Statistics/CustomerStatistics.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Customer\Statistics\CustomerStatistics";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("private $perChannelsStatistics")
        .method("__construct(array $perChannelStatistics)", constructor)
        .method("getAllOrdersCount(): int", get_all_orders_count)
        .getter("getPerChannelsStatistics(): array", "perChannelsStatistics")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let per_channel_statistics = &args[0];
    assert::all_is_instance_of(&[
        per_channel_statistics,
        &Value::from(r"Sylius\Component\Core\Customer\Statistics\PerChannelCustomerStatistics"),
    ])?;
    this.set("perChannelsStatistics", per_channel_statistics.clone())?;
    Ok(Value::Null)
}

/// `getAllOrdersCount()`.
fn get_all_orders_count(this: &Value, _: &[Value]) -> Outcome {
    php::array_sum(&[&php::array_map(&[
        &php::closure(move |args| {
            let statistics = &args[0];
            statistics.call("getOrdersCount", &[])
        }),
        &this.get("perChannelsStatistics")?,
    ])?])
}
