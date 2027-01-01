//! `UnitPercentageDiscountPromotionActionCommand`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Promotion/Action/UnitPercentageDiscountPromotionActionCommand.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Component\Core\Promotion\Action\UnitPercentageDiscountPromotionActionCommand";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Component\Core\Promotion\Action\UnitDiscountPromotionActionCommand")
        .import(&[
            r"Sylius\Component\Core\Model\OrderItemInterface",
            r"Sylius\Component\Core\Promotion\Filter\FilterInterface",
            r"Sylius\Component\Promotion\Model\PromotionInterface",
            r"Sylius\Component\Promotion\Model\PromotionSubjectInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .property("private FilterInterface $priceRangeFilter")
        .property("private FilterInterface $taxonFilter")
        .property("private FilterInterface $productFilter")
        .method(
            "__construct(\
                 FactoryInterface $adjustmentFactory, FilterInterface $priceRangeFilter, \
                 FilterInterface $taxonFilter, FilterInterface $productFilter)",
            constructor,
        )
        .method(
            "execute(\
                 PromotionSubjectInterface $subject, array $configuration, PromotionInterface \
                 $promotion): bool",
            execute,
        )
        .method(
            "private setUnitsAdjustments(\
                 OrderItemInterface $item, int $promotionAmount, PromotionInterface \
                 $promotion): void",
            set_units_adjustments,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("priceRangeFilter", args[1].clone())?;
    this.set("taxonFilter", args[2].clone())?;
    this.set("productFilter", args[3].clone())?;
    let adjustment_factory = &args[0];
    this.call_of(
        r"Sylius\Component\Core\Promotion\Action\UnitDiscountPromotionActionCommand",
        "__construct",
        &[adjustment_factory],
    )?;
    Ok(Value::Null)
}

/// `execute()`.
fn execute(this: &Value, args: &[Value]) -> Outcome {
    let subject = &args[0];
    let configuration = &args[1];
    let promotion = &args[2];
    if !subject.is_a(r"Sylius\Component\Core\Model\OrderInterface") {
        return Err(resource::exception::unexpected_type(&[
            subject,
            &Value::from(r"Sylius\Component\Core\Model\OrderInterface"),
        ])?);
    }
    let channel_code = subject.call("getChannel", &[])?.call("getCode", &[])?;
    if !configuration.has_item(&channel_code)?
        || !configuration
            .item(&channel_code)?
            .has_item(&Value::from("percentage"))?
    {
        return Ok(Value::from(false));
    }
    let mut filtered_items = this.get("priceRangeFilter")?.call(
        "filter",
        &[
            &subject.call("getItems", &[])?.call("toArray", &[])?,
            &php::array_merge(&[
                &Value::from(php_array!["channel" => subject.call("getChannel", &[])?]),
                &configuration.item(&channel_code)?,
            ])?,
        ],
    )?;
    filtered_items = this.get("taxonFilter")?.call(
        "filter",
        &[&filtered_items, &configuration.item(&channel_code)?],
    )?;
    filtered_items = this.get("productFilter")?.call(
        "filter",
        &[&filtered_items, &configuration.item(&channel_code)?],
    )?;
    if !filtered_items.is_truthy() {
        return Ok(Value::from(false));
    }
    for (_, item) in filtered_items.pairs()? {
        let promotion_amount = php::intval(&php::round(&[&ops::mul(
            &item.call("getUnitPrice", &[])?,
            &configuration
                .item(&channel_code)?
                .item(&Value::from("percentage"))?,
        )?])?);
        this.call(
            "setUnitsAdjustments",
            &[&item, &promotion_amount, promotion],
        )?;
    }
    Ok(Value::from(true))
}

/// `setUnitsAdjustments()`.
fn set_units_adjustments(this: &Value, args: &[Value]) -> Outcome {
    let item = &args[0];
    let promotion_amount = &args[1];
    let promotion = &args[2];
    for (_, unit) in item.call("getUnits", &[])?.pairs()? {
        this.call("addAdjustmentToUnit", &[&unit, promotion_amount, promotion])?;
    }
    Ok(Value::Null)
}
