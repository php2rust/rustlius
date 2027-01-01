//! `MinimumPriceDistributor`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Distributor/MinimumPriceDistributor.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Distributor\MinimumPriceDistributor";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Core\Distributor\MinimumPriceDistributorInterface"])
        .import(&[
            r"Sylius\Component\Core\Model\ChannelInterface",
            r"Sylius\Component\Core\Model\OrderItemInterface",
        ])
        .property("private ProportionalIntegerDistributorInterface $proportionalIntegerDistributor")
        .method(
            "__construct(ProportionalIntegerDistributorInterface $proportionalIntegerDistributor)",
            constructor,
        )
        .method(
            "distribute(\
                 array $orderItems, int $amount, ChannelInterface $channel, bool \
                 $appliesOnDiscounted): array",
            distribute,
        )
        .method(
            "private processDistributionWithMinimumPrice(\
                 array $orderItems, int $amount, ChannelInterface $channel, bool \
                 $appliesOnDiscounted): array",
            process_distribution_with_minimum_price,
        )
        .method(
            "private exceedsOrderItemMinimumPrice(\
                 int $orderItemTotal, int $minimumPriceAdjustedByCurrentDiscount, int \
                 $proposedPromotion): bool",
            exceeds_order_item_minimum_price,
        )
        .method(
            "private getTotalPrice(\
                 OrderItemInterface $orderItem, bool $appliesOnDiscounted, ChannelInterface \
                 $channel): int",
            get_total_price,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("proportionalIntegerDistributor", args[0].clone())?;
    Ok(Value::Null)
}

/// `distribute()`.
fn distribute(this: &Value, args: &[Value]) -> Outcome {
    let order_items = &args[0];
    let amount = &args[1];
    let channel = &args[2];
    let applies_on_discounted = &args[3];
    assert::all_is_instance_of(&[
        order_items,
        &Value::from(r"Sylius\Component\Core\Model\OrderItemInterface"),
    ])?;
    let mut order_items_to_process = Value::from(PhpArray::new());
    for (index, order_item) in order_items.pairs()? {
        let variant = order_item.call("getVariant", &[])?;
        let mut minimum_price = variant
            .call("getChannelPricingForChannel", &[channel])?
            .call("getMinimumPrice", &[])?;
        minimum_price = ops::mul(&minimum_price, &order_item.call("getQuantity", &[])?)?;
        php::assign(
            &mut order_items_to_process,
            &[Some(php::concat(&[&Value::from("order-item-"), &index])?)],
            Value::from(
                php_array!["orderItem" => order_item.clone(), "minimumPrice" => minimum_price.clone()],
            ),
        )?;
    }
    php::array_values(&[&php::array_map(&[
        &php::closure(move |args| {
            let processed_order_item = &args[0];
            processed_order_item.item(&Value::from("promotion"))
        }),
        &this.call(
            "processDistributionWithMinimumPrice",
            &[
                &order_items_to_process,
                amount,
                channel,
                applies_on_discounted,
            ],
        )?,
    ])?])
}

/// `processDistributionWithMinimumPrice()`.
fn process_distribution_with_minimum_price(this: &Value, args: &[Value]) -> Outcome {
    let mut order_items = args[0].clone();
    let amount = &args[1];
    let channel = &args[2];
    let applies_on_discounted = &args[3];
    let totals = php::array_values(&[&php::array_map(&[
        &{
            let this = this.clone();
            let applies_on_discounted = applies_on_discounted.clone();
            let channel = channel.clone();
            php::closure(move |args| {
                let this = &this;
                let order_item_data = &args[0];
                this.call(
                    "getTotalPrice",
                    &[
                        &order_item_data.item(&Value::from("orderItem"))?,
                        &applies_on_discounted,
                        &channel,
                    ],
                )
            })
        },
        &order_items,
    ])?])?;
    let promotions_to_distribute = php::array_combine(&[
        &php::array_keys(&[&order_items])?,
        &this
            .get("proportionalIntegerDistributor")?
            .call("distribute", &[&totals, amount])?,
    ])?;
    for (index, promotion) in promotions_to_distribute.pairs()? {
        php::assign(
            &mut order_items,
            &[Some(index.clone()), Some("promotion".into())],
            promotion.clone(),
        )?;
    }
    let mut left_amount = Value::from(0);
    let mut distributable_items = Value::from(PhpArray::new());
    for (index, distribution) in order_items.pairs()? {
        let order_item = distribution.item(&Value::from("orderItem"))?;
        let minimum_price_adjusted_by_current_discount =
            distribution.item(&Value::from("minimumPrice"))?;
        let proposed_promotion = distribution.item(&Value::from("promotion"))?;
        if this
            .call(
                "exceedsOrderItemMinimumPrice",
                &[
                    &order_item.call("getTotal", &[])?,
                    &minimum_price_adjusted_by_current_discount,
                    &proposed_promotion,
                ],
            )?
            .is_truthy()
        {
            left_amount = ops::add(
                &left_amount,
                &ops::sub(
                    &ops::add(&order_item.call("getTotal", &[])?, &proposed_promotion)?,
                    &minimum_price_adjusted_by_current_discount,
                )?,
            )?;
            php::assign(
                &mut order_items,
                &[Some(index.clone()), Some("promotion".into())],
                ops::sub(
                    &minimum_price_adjusted_by_current_discount,
                    &order_item.call("getTotal", &[])?,
                )?,
            )?;
            continue;
        }
        php::assign(
            &mut distributable_items,
            &[Some(index.clone())],
            Value::from(
                php_array!["orderItem" => order_item.clone(), "minimumPrice" => ops::sub(&distribution.item(&Value::from("minimumPrice"))?, &proposed_promotion)?],
            ),
        )?;
    }
    if same(&left_amount, &Value::from(0)) || !distributable_items.is_truthy() {
        return Ok(order_items);
    }
    let nested_distributions = this.call(
        "processDistributionWithMinimumPrice",
        &[
            &distributable_items,
            &left_amount,
            channel,
            applies_on_discounted,
        ],
    )?;
    for (index, distribution) in nested_distributions.pairs()? {
        {
            let value = ops::add(
                &order_items.item(&index)?.item(&Value::from("promotion"))?,
                &distribution.item(&Value::from("promotion"))?,
            )?;
            php::assign(
                &mut order_items,
                &[Some(index.clone()), Some("promotion".into())],
                value,
            )?;
        }
    }
    Ok(order_items)
}

/// `exceedsOrderItemMinimumPrice()`.
fn exceeds_order_item_minimum_price(_: &Value, args: &[Value]) -> Outcome {
    let order_item_total = &args[0];
    let minimum_price_adjusted_by_current_discount = &args[1];
    let proposed_promotion = &args[2];
    Ok(Value::from(!ops::less(
        minimum_price_adjusted_by_current_discount,
        &ops::add(order_item_total, proposed_promotion)?,
    )))
}

/// `getTotalPrice()`.
fn get_total_price(_: &Value, args: &[Value]) -> Outcome {
    let order_item = &args[0];
    let applies_on_discounted = &args[1];
    let channel = &args[2];
    let variant = order_item.call("getVariant", &[])?;
    if same(applies_on_discounted, &Value::from(false))
        && !variant
            .call("getAppliedPromotionsForChannel", &[channel])?
            .call("isEmpty", &[])?
            .is_truthy()
    {
        return Ok(Value::from(0));
    }
    order_item.call("getTotal", &[])
}
