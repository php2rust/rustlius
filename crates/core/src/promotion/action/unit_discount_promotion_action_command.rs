//! `UnitDiscountPromotionActionCommand`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Promotion/Action/UnitDiscountPromotionActionCommand.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Component\Core\Promotion\Action\UnitDiscountPromotionActionCommand";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .abstract_class()
        .implements(&[r"Sylius\Component\Promotion\Action\PromotionActionCommandInterface"])
        .import(&[
            r"Sylius\Component\Core\Model\OrderItemInterface",
            r"Sylius\Component\Core\Model\OrderItemUnitInterface",
            r"Sylius\Component\Order\Model\AdjustmentInterface",
            r"Sylius\Component\Promotion\Model\PromotionInterface",
            r"Sylius\Component\Promotion\Model\PromotionSubjectInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .property("protected FactoryInterface $adjustmentFactory")
        .method(
            "__construct(FactoryInterface $adjustmentFactory)",
            constructor,
        )
        .method(
            "revert(\
                 PromotionSubjectInterface $subject, array $configuration, PromotionInterface \
                 $promotion): void",
            revert,
        )
        .method(
            "protected removeUnitsAdjustment(\
                 OrderItemInterface $item, PromotionInterface $promotion): void",
            remove_units_adjustment,
        )
        .method(
            "protected removeUnitOrderItemAdjustments(\
                 OrderItemUnitInterface $unit, PromotionInterface $promotion): void",
            remove_unit_order_item_adjustments,
        )
        .method(
            "protected addAdjustmentToUnit(\
                 OrderItemUnitInterface $unit, int $amount, PromotionInterface $promotion): \
                 void",
            add_adjustment_to_unit,
        )
        .method(
            "protected createAdjustment(\
                 PromotionInterface $promotion, string $type = 'order_promotion'): \
                 AdjustmentInterface",
            create_adjustment,
        )
        .method(
            "private calculate(int $unitTotal, ?int $minimumPrice, int $promotionAmount): int",
            calculate,
        )
        .method(
            "private canPromotionBeApplied(\
                 OrderItemUnitInterface $unit, PromotionInterface $promotion): bool",
            can_promotion_be_applied,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("adjustmentFactory", args[0].clone())?;
    Ok(Value::Null)
}

/// `revert()`.
fn revert(this: &Value, args: &[Value]) -> Outcome {
    let subject = &args[0];
    let promotion = &args[2];
    if !subject.is_a(r"Sylius\Component\Core\Model\OrderInterface") {
        return Err(resource::exception::unexpected_type(&[
            subject,
            &Value::from(r"Sylius\Component\Core\Model\OrderInterface"),
        ])?);
    }
    for (_, item) in subject.call("getItems", &[])?.pairs()? {
        this.call("removeUnitsAdjustment", &[&item, promotion])?;
    }
    Ok(Value::Null)
}

/// `removeUnitsAdjustment()`.
fn remove_units_adjustment(this: &Value, args: &[Value]) -> Outcome {
    let item = &args[0];
    let promotion = &args[1];
    for (_, unit) in item.call("getUnits", &[])?.pairs()? {
        this.call("removeUnitOrderItemAdjustments", &[&unit, promotion])?;
    }
    Ok(Value::Null)
}

/// `removeUnitOrderItemAdjustments()`.
fn remove_unit_order_item_adjustments(_: &Value, args: &[Value]) -> Outcome {
    let unit = &args[0];
    let promotion = &args[1];
    for (_, adjustment) in unit
        .call("getAdjustments", &[&Value::from("order_unit_promotion")])?
        .pairs()?
    {
        if same(
            &promotion.call("getCode", &[])?,
            &adjustment.call("getOriginCode", &[])?,
        ) {
            unit.call("removeAdjustment", &[&adjustment])?;
        }
    }
    Ok(Value::Null)
}

/// `addAdjustmentToUnit()`.
fn add_adjustment_to_unit(this: &Value, args: &[Value]) -> Outcome {
    let unit = &args[0];
    let amount = &args[1];
    let promotion = &args[2];
    if !this
        .call("canPromotionBeApplied", &[unit, promotion])?
        .is_truthy()
    {
        return Ok(Value::Null);
    }
    let adjustment = this.call(
        "createAdjustment",
        &[promotion, &Value::from("order_unit_promotion")],
    )?;
    let order_item = unit.call("getOrderItem", &[])?;
    let variant = order_item.call("getVariant", &[])?;
    let order = order_item.call("getOrder", &[])?;
    let channel = order.call("getChannel", &[])?;
    let minimum_price = variant
        .call("getChannelPricingForChannel", &[&channel])?
        .call("getMinimumPrice", &[])?;
    adjustment.call(
        "setAmount",
        &[&this.call(
            "calculate",
            &[
                &unit.call("getTotal", &[])?,
                &minimum_price,
                &ops::neg(amount)?,
            ],
        )?],
    )?;
    unit.call("addAdjustment", &[&adjustment])?;
    Ok(Value::Null)
}

/// `createAdjustment()`.
fn create_adjustment(this: &Value, args: &[Value]) -> Outcome {
    let promotion = &args[0];
    let type_ = &args[1];
    let adjustment = this.get("adjustmentFactory")?.call("createNew", &[])?;
    adjustment.call("setType", &[type_])?;
    adjustment.call("setLabel", &[&promotion.call("getName", &[])?])?;
    adjustment.call("setOriginCode", &[&promotion.call("getCode", &[])?])?;
    Ok(adjustment)
}

/// `calculate()`.
fn calculate(_: &Value, args: &[Value]) -> Outcome {
    let unit_total = &args[0];
    let minimum_price = &args[1];
    let promotion_amount = &args[2];
    if !ops::less(minimum_price, &ops::add(unit_total, promotion_amount)?) {
        return ops::sub(minimum_price, unit_total);
    }
    Ok(promotion_amount.clone())
}

/// `canPromotionBeApplied()`.
fn can_promotion_be_applied(_: &Value, args: &[Value]) -> Outcome {
    let unit = &args[0];
    let promotion = &args[1];
    if promotion.call("getAppliesToDiscounted", &[])?.is_truthy() {
        return Ok(Value::from(true));
    }
    let item = unit.call("getOrderItem", &[])?;
    let variant = item.call("getVariant", &[])?;
    if variant.is_null() {
        return Ok(Value::from(false));
    }
    let order = item.call("getOrder", &[])?;
    variant
        .call(
            "getAppliedPromotionsForChannel",
            &[&order.call("getChannel", &[])?],
        )?
        .call("isEmpty", &[])
}
