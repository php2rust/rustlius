//! `CustomerStatisticsProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Customer/Statistics/CustomerStatisticsProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Customer\Statistics\CustomerStatisticsProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Core\Customer\Statistics\CustomerStatisticsProviderInterface",
        ])
        .import(&[
            r"Sylius\Component\Core\Model\ChannelInterface",
            r"Sylius\Component\Core\Model\CustomerInterface",
            r"Sylius\Component\Core\Repository\OrderRepositoryInterface",
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
        ])
        .property("private OrderRepositoryInterface $orderRepository")
        .property("private RepositoryInterface $channelRepository")
        .method(
            "__construct(\
                 OrderRepositoryInterface $orderRepository, RepositoryInterface \
                 $channelRepository)",
            constructor,
        )
        .method(
            "getCustomerStatistics(CustomerInterface $customer): CustomerStatistics",
            get_customer_statistics,
        )
        .method(
            "private getOrdersSummedTotal(array $orders): int",
            get_orders_summed_total,
        )
        .method(
            "private filterOrdersByChannel(array $orders, ChannelInterface $channel): array",
            filter_orders_by_channel,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("orderRepository", args[0].clone())?;
    this.set("channelRepository", args[1].clone())?;
    Ok(Value::Null)
}

/// `getCustomerStatistics()`.
fn get_customer_statistics(this: &Value, args: &[Value]) -> Outcome {
    let customer = &args[0];
    let orders = this
        .get("orderRepository")?
        .call("findForCustomerStatistics", &[customer])?;
    if !orders.is_truthy() {
        return construct(
            r"Sylius\Component\Core\Customer\Statistics\CustomerStatistics",
            &[&Value::from(PhpArray::new())],
        );
    }
    let mut per_channel_customer_statistics_array = Value::from(PhpArray::new());
    let channels = this.get("channelRepository")?.call("findAll", &[])?;
    for (_, channel) in channels.pairs()? {
        let channel_orders = this.call("filterOrdersByChannel", &[&orders, &channel])?;
        if !channel_orders.is_truthy() {
            continue;
        }
        php::assign(
            &mut per_channel_customer_statistics_array,
            &[None],
            construct(
                r"Sylius\Component\Core\Customer\Statistics\PerChannelCustomerStatistics",
                &[
                    &php::count(&[&channel_orders])?,
                    &this.call("getOrdersSummedTotal", &[&channel_orders])?,
                    &channel,
                ],
            )?,
        )?;
    }
    construct(
        r"Sylius\Component\Core\Customer\Statistics\CustomerStatistics",
        &[&per_channel_customer_statistics_array],
    )
}

/// `getOrdersSummedTotal()`.
fn get_orders_summed_total(_: &Value, args: &[Value]) -> Outcome {
    let orders = &args[0];
    php::array_sum(&[&php::array_map(&[
        &php::closure(move |args| {
            let order = &args[0];
            order.call("getTotal", &[])
        }),
        orders,
    ])?])
}

/// `filterOrdersByChannel()`.
fn filter_orders_by_channel(_: &Value, args: &[Value]) -> Outcome {
    let orders = &args[0];
    let channel = &args[1];
    php::array_filter(&[orders, &{
        let channel = channel.clone();
        php::closure(move |args| {
            let order = &args[0];
            Ok(Value::from(same(&order.call("getChannel", &[])?, &channel)))
        })
    }])
}
