//! `BusinessActivitySummaryProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Statistics/Provider/BusinessActivitySummaryProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Component\Core\Statistics\Provider\BusinessActivitySummaryProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Core\Statistics\Provider\BusinessActivitySummaryProviderInterface",
        ])
        .import(&[
            "DatePeriod",
            r"Sylius\Component\Core\Model\ChannelInterface",
            r"Sylius\Component\Core\Repository\CustomerRepositoryInterface",
            r"Sylius\Component\Core\Repository\OrderRepositoryInterface",
            r"Sylius\Component\Core\Statistics\ValueObject\BusinessActivitySummary",
        ])
        .property("private OrderRepositoryInterface $orderRepository")
        .property("private CustomerRepositoryInterface $customerRepository")
        .method(
            "__construct(\
                 OrderRepositoryInterface $orderRepository, CustomerRepositoryInterface \
                 $customerRepository)",
            constructor,
        )
        .method(
            "provide(DatePeriod $datePeriod, ChannelInterface $channel): BusinessActivitySummary",
            provide,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("orderRepository", args[0].clone())?;
    this.set("customerRepository", args[1].clone())?;
    Ok(Value::Null)
}

/// `provide()`.
fn provide(this: &Value, args: &[Value]) -> Outcome {
    let date_period = &args[0];
    let channel = &args[1];
    construct(
        r"Sylius\Component\Core\Statistics\ValueObject\BusinessActivitySummary",
        &[
            &this.get("orderRepository")?.call(
                "getTotalPaidSalesForChannelInPeriod",
                &[
                    channel,
                    &date_period.call("getStartDate", &[])?,
                    &date_period.call("getEndDate", &[])?,
                ],
            )?,
            &this.get("orderRepository")?.call(
                "countPaidForChannelInPeriod",
                &[
                    channel,
                    &date_period.call("getStartDate", &[])?,
                    &date_period.call("getEndDate", &[])?,
                ],
            )?,
            &this.get("customerRepository")?.call(
                "countCustomersInPeriod",
                &[
                    &date_period.call("getStartDate", &[])?,
                    &date_period.call("getEndDate", &[])?,
                ],
            )?,
        ],
    )
}
