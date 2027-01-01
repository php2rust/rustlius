//! `DiscountPromotionActionCommand`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Promotion/Action/DiscountPromotionActionCommand.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Promotion\Action\DiscountPromotionActionCommand";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .abstract_class()
        .implements(&[r"Sylius\Component\Promotion\Action\PromotionActionCommandInterface"])
        .import(&[
            r"Sylius\Component\Core\Model\OrderItemUnitInterface",
            r"Sylius\Component\Promotion\Model\PromotionInterface",
            r"Sylius\Component\Promotion\Model\PromotionSubjectInterface",
        ])
        .method(
            "protected isConfigurationValid(array $configuration): void",
            |_, _| {
                Err(php::abstract_method(
                    r"Sylius\Component\Core\Promotion\Action\DiscountPromotionActionCommand",
                    "isConfigurationValid",
                ))
            },
        )
        .method(
            "revert(\
                 PromotionSubjectInterface $subject, array $configuration, PromotionInterface \
                 $promotion): void",
            revert,
        )
        .method(
            "protected isSubjectValid(PromotionSubjectInterface $subject): bool",
            is_subject_valid,
        )
        .method(
            "private removeUnitOrderPromotionAdjustmentsByOrigin(\
                 OrderItemUnitInterface $unit, PromotionInterface $promotion): void",
            remove_unit_order_promotion_adjustments_by_origin,
        )
        .register();
}

/// `revert()`.
fn revert(this: &Value, args: &[Value]) -> Outcome {
    let subject = &args[0];
    let promotion = &args[2];
    assert::is_instance_of(&[
        subject,
        &Value::from(r"Sylius\Component\Core\Model\OrderInterface"),
    ])?;
    if !this.call("isSubjectValid", &[subject])?.is_truthy() {
        return Ok(Value::Null);
    }
    for (_, item) in subject.call("getItems", &[])?.pairs()? {
        for (_, unit) in item.call("getUnits", &[])?.pairs()? {
            this.call(
                "removeUnitOrderPromotionAdjustmentsByOrigin",
                &[&unit, promotion],
            )?;
        }
    }
    Ok(Value::Null)
}

/// `isSubjectValid()`.
fn is_subject_valid(_: &Value, args: &[Value]) -> Outcome {
    let subject = &args[0];
    assert::is_instance_of(&[
        subject,
        &Value::from(r"Sylius\Component\Core\Model\OrderInterface"),
    ])?;
    Ok(Value::from(!same(
        &Value::from(0),
        &subject.call("countItems", &[])?,
    )))
}

/// `removeUnitOrderPromotionAdjustmentsByOrigin()`.
fn remove_unit_order_promotion_adjustments_by_origin(_: &Value, args: &[Value]) -> Outcome {
    let unit = &args[0];
    let promotion = &args[1];
    for (_, adjustment) in unit
        .call("getAdjustments", &[&Value::from("order_promotion")])?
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
