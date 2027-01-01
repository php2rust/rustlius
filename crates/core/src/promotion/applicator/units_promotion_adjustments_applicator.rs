//! `UnitsPromotionAdjustmentsApplicator`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Promotion/Applicator/UnitsPromotionAdjustmentsApplicator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Component\Core\Promotion\Applicator\UnitsPromotionAdjustmentsApplicator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Component\Core\Promotion\Applicator\UnitsPromotionAdjustmentsApplicatorInterface"])
.import(&[r"Sylius\Component\Core\Distributor\IntegerDistributorInterface", r"Sylius\Component\Core\Model\ChannelInterface", r"Sylius\Component\Core\Model\OrderInterface", r"Sylius\Component\Core\Model\OrderItemInterface", r"Sylius\Component\Order\Factory\AdjustmentFactoryInterface", r"Sylius\Component\Order\Model\OrderItemUnitInterface", r"Sylius\Component\Promotion\Model\PromotionInterface"])
.property("private AdjustmentFactoryInterface $adjustmentFactory")
.property("private IntegerDistributorInterface $distributor")
.method("__construct(\
                 AdjustmentFactoryInterface $adjustmentFactory, IntegerDistributorInterface \
                 $distributor)", constructor)
.method("apply(\
                 OrderInterface $order, PromotionInterface $promotion, array \
                 $adjustmentsAmounts): void", apply)
.method("private applyAdjustmentsOnItemUnits(\
                 OrderItemInterface $item, PromotionInterface $promotion, int \
                 $itemPromotionAmount, ChannelInterface $channel): void", apply_adjustments_on_item_units)
.method("private addAdjustment(\
                 PromotionInterface $promotion, OrderItemUnitInterface $unit, int $amount): \
                 void", add_adjustment)
.method("private calculate(int $itemTotal, int $minimumPrice, int $promotionAmount): int", calculate)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("adjustmentFactory", args[0].clone())?;
    this.set("distributor", args[1].clone())?;
    Ok(Value::Null)
}

/// `apply()`.
fn apply(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    let promotion = &args[1];
    let adjustments_amounts = &args[2];
    assert::eq(&[
        &order.call("countItems", &[])?,
        &php::count(&[adjustments_amounts])?,
    ])?;
    let mut i = Value::from(0);
    for (_, item) in order.call("getItems", &[])?.pairs()? {
        let adjustment_amount = adjustments_amounts.item(&{
            let old = i.clone();
            i = ops::add(&i, &Value::from(1))?;
            old
        })?;
        if same(&Value::from(0), &adjustment_amount) {
            continue;
        }
        this.call(
            "applyAdjustmentsOnItemUnits",
            &[
                &item,
                promotion,
                &adjustment_amount,
                &order.call("getChannel", &[])?,
            ],
        )?;
    }
    Ok(Value::Null)
}

/// `applyAdjustmentsOnItemUnits()`.
fn apply_adjustments_on_item_units(this: &Value, args: &[Value]) -> Outcome {
    let item = &args[0];
    let promotion = &args[1];
    let item_promotion_amount = &args[2];
    let channel = &args[3];
    let mut split_promotion_amount = this.get("distributor")?.call(
        "distribute",
        &[item_promotion_amount, &item.call("getQuantity", &[])?],
    )?;
    php::sort(&mut split_promotion_amount, &[&Value::from(1)])?;
    let mut order_units = item.call("getUnits", &[])?.call("toArray", &[])?;
    php::usort(
        &mut order_units,
        &[&php::closure(move |args| {
            let a = &args[0];
            let b = &args[1];
            Ok(Value::from(ops::spaceship(
                &b.call("getAdjustmentsTotal", &[])?,
                &a.call("getAdjustmentsTotal", &[])?,
            )))
        })],
    )?;
    let variant_minimum_price = item
        .call("getVariant", &[])?
        .call("getChannelPricingForChannel", &[channel])?
        .call("getMinimumPrice", &[])?;
    let mut i = Value::from(0);
    for (_, unit) in order_units.pairs()? {
        let promotion_amount = split_promotion_amount.item(&{
            let old = i.clone();
            i = ops::add(&i, &Value::from(1))?;
            old
        })?;
        if same(&Value::from(0), &promotion_amount) {
            continue;
        }
        this.call(
            "addAdjustment",
            &[
                promotion,
                &unit,
                &this.call(
                    "calculate",
                    &[
                        &unit.call("getTotal", &[])?,
                        &variant_minimum_price,
                        &promotion_amount,
                    ],
                )?,
            ],
        )?;
    }
    Ok(Value::Null)
}

/// `addAdjustment()`.
fn add_adjustment(this: &Value, args: &[Value]) -> Outcome {
    let promotion = &args[0];
    let unit = &args[1];
    let amount = &args[2];
    let adjustment = this.get("adjustmentFactory")?.call(
        "createWithData",
        &[
            &Value::from("order_promotion"),
            &promotion.call("getName", &[])?,
            amount,
        ],
    )?;
    adjustment.call("setOriginCode", &[&promotion.call("getCode", &[])?])?;
    unit.call("addAdjustment", &[&adjustment])?;
    Ok(Value::Null)
}

/// `calculate()`.
fn calculate(_: &Value, args: &[Value]) -> Outcome {
    let item_total = &args[0];
    let minimum_price = &args[1];
    let promotion_amount = &args[2];
    if !ops::less(minimum_price, &ops::add(item_total, promotion_amount)?) {
        return ops::sub(minimum_price, item_total);
    }
    Ok(promotion_amount.clone())
}
