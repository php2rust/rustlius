//! `FixedDiscountPromotionActionCommand`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Promotion/Action/FixedDiscountPromotionActionCommand.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Component\Core\Promotion\Action\FixedDiscountPromotionActionCommand";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).extends(r"Sylius\Component\Core\Promotion\Action\DiscountPromotionActionCommand")
.import(&[r"Sylius\Component\Core\Distributor\MinimumPriceDistributorInterface", r"Sylius\Component\Core\Distributor\ProportionalIntegerDistributorInterface", r"Sylius\Component\Core\Model\OrderInterface", r"Sylius\Component\Core\Promotion\Applicator\UnitsPromotionAdjustmentsApplicatorInterface", r"Sylius\Component\Promotion\Model\PromotionInterface", r"Sylius\Component\Promotion\Model\PromotionSubjectInterface"])
.property("private ProportionalIntegerDistributorInterface $distributor")
.property("private UnitsPromotionAdjustmentsApplicatorInterface $unitsPromotionAdjustmentsApplicator")
.property("private ?MinimumPriceDistributorInterface $minimumPriceDistributor")
.method("__construct(\
                 ProportionalIntegerDistributorInterface $distributor, \
                 UnitsPromotionAdjustmentsApplicatorInterface \
                 $unitsPromotionAdjustmentsApplicator, ?MinimumPriceDistributorInterface \
                 $minimumPriceDistributor = null)", constructor)
.method("execute(\
                 PromotionSubjectInterface $subject, array $configuration, PromotionInterface \
                 $promotion): bool", execute)
.method("protected isConfigurationValid(array $configuration): void", is_configuration_valid)
.method("private calculateAdjustmentAmount(\
                 int $promotionSubjectTotal, int $targetPromotionAmount): int", calculate_adjustment_amount)
.method("private getSubjectTotal(OrderInterface $order, PromotionInterface $promotion): int", get_subject_total)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("distributor", args[0].clone())?;
    this.set("unitsPromotionAdjustmentsApplicator", args[1].clone())?;
    this.set("minimumPriceDistributor", args[2].clone())?;
    Ok(Value::Null)
}

/// `execute()`.
fn execute(this: &Value, args: &[Value]) -> Outcome {
    let subject = &args[0];
    let configuration = &args[1];
    let promotion = &args[2];
    let split_promotion;
    assert::is_instance_of(&[
        subject,
        &Value::from(r"Sylius\Component\Core\Model\OrderInterface"),
    ])?;
    if !this.call("isSubjectValid", &[subject])?.is_truthy() {
        return Ok(Value::from(false));
    }
    let channel_code = subject.call("getChannel", &[])?.call("getCode", &[])?;
    if !configuration.has_item(&channel_code)? {
        return Ok(Value::from(false));
    }
    match php::attempt(|| {
        this.call(
            "isConfigurationValid",
            &[&configuration.item(&channel_code)?],
        )?;
        Ok(())
    }) {
        Ok(()) => {}
        Err(thrown) if php::is_thrown(&thrown, &["InvalidArgumentException"]) => {
            return Ok(Value::from(false));
        }
        Err(thrown) => return Err(thrown),
    }
    let subject_total = this.call("getSubjectTotal", &[subject, promotion])?;
    let promotion_amount = this.call(
        "calculateAdjustmentAmount",
        &[
            &subject_total,
            &configuration
                .item(&channel_code)?
                .item(&Value::from("amount"))?,
        ],
    )?;
    if same(&Value::from(0), &promotion_amount) {
        return Ok(Value::from(false));
    }
    if this.get("minimumPriceDistributor")?.is_null() {
        let mut items_total = Value::from(PhpArray::new());
        for (_, order_item) in subject.call("getItems", &[])?.pairs()? {
            if promotion.call("getAppliesToDiscounted", &[])?.is_truthy() {
                php::assign(&mut items_total, &[None], order_item.call("getTotal", &[])?)?;
                continue;
            }
            let variant = order_item.call("getVariant", &[])?;
            if !variant
                .call(
                    "getAppliedPromotionsForChannel",
                    &[&subject.call("getChannel", &[])?],
                )?
                .call("isEmpty", &[])?
                .is_truthy()
            {
                php::assign(&mut items_total, &[None], Value::from(0))?;
                continue;
            }
            php::assign(&mut items_total, &[None], order_item.call("getTotal", &[])?)?;
        }
        split_promotion = this
            .get("distributor")?
            .call("distribute", &[&items_total, &promotion_amount])?;
    } else {
        split_promotion = this.get("minimumPriceDistributor")?.call(
            "distribute",
            &[
                &subject.call("getItems", &[])?.call("toArray", &[])?,
                &promotion_amount,
                &subject.call("getChannel", &[])?,
                &promotion.call("getAppliesToDiscounted", &[])?,
            ],
        )?;
    }
    this.get("unitsPromotionAdjustmentsApplicator")?
        .call("apply", &[subject, promotion, &split_promotion])?;
    Ok(Value::from(true))
}

/// `isConfigurationValid()`.
fn is_configuration_valid(_: &Value, args: &[Value]) -> Outcome {
    let configuration = &args[0];
    assert::key_exists(&[configuration, &Value::from("amount")])?;
    assert::integer(&[&configuration.item(&Value::from("amount"))?])?;
    Ok(Value::Null)
}

/// `calculateAdjustmentAmount()`.
fn calculate_adjustment_amount(_: &Value, args: &[Value]) -> Outcome {
    let promotion_subject_total = &args[0];
    let target_promotion_amount = &args[1];
    ops::mul(
        &Value::from(-1),
        &php::min(&[promotion_subject_total, target_promotion_amount])?,
    )
}

/// `getSubjectTotal()`.
fn get_subject_total(_: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    let promotion = &args[1];
    Ok(
        if promotion.call("getAppliesToDiscounted", &[])?.is_truthy() {
            order.call("getPromotionSubjectTotal", &[])?
        } else {
            order.call("getNonDiscountedItemsTotal", &[])?
        },
    )
}
