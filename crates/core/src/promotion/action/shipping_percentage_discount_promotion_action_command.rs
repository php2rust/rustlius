//! `ShippingPercentageDiscountPromotionActionCommand`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Promotion/Action/ShippingPercentageDiscountPromotionActionCommand.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Component\Core\Promotion\Action\ShippingPercentageDiscountPromotionActionCommand";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Promotion\Action\PromotionActionCommandInterface"])
        .import(&[
            r"Sylius\Component\Core\Model\ShipmentInterface",
            r"Sylius\Component\Order\Model\AdjustmentInterface",
            r"Sylius\Component\Promotion\Model\PromotionInterface",
            r"Sylius\Component\Promotion\Model\PromotionSubjectInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .property("private FactoryInterface $adjustmentFactory")
        .method(
            "__construct(FactoryInterface $adjustmentFactory)",
            constructor,
        )
        .method(
            "execute(\
                 PromotionSubjectInterface $subject, array $configuration, PromotionInterface \
                 $promotion): bool",
            execute,
        )
        .method(
            "revert(\
                 PromotionSubjectInterface $subject, array $configuration, PromotionInterface \
                 $promotion): void",
            revert,
        )
        .method(
            "private createAdjustment(\
                 PromotionInterface $promotion, string $type = 'order_shipping_promotion'): \
                 AdjustmentInterface",
            create_adjustment,
        )
        .method(
            "private removePromotionFromShipment(\
                 PromotionInterface $promotion, ShipmentInterface $shipment): void",
            remove_promotion_from_shipment,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("adjustmentFactory", args[0].clone())?;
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
    if !configuration.has_item(&Value::from("percentage"))? {
        return Ok(Value::from(false));
    }
    if !subject.call("hasShipments", &[])?.is_truthy() {
        return Ok(Value::from(false));
    }
    let mut result = Value::from(false);
    for (_, shipment) in subject.call("getShipments", &[])?.pairs()? {
        let max_discount = ops::add(
            &shipment.call("getAdjustmentsTotal", &[&Value::from("shipping")])?,
            &shipment.call(
                "getAdjustmentsTotal",
                &[&Value::from("order_shipping_promotion")],
            )?,
        )?;
        assert::integer(&[&max_discount])?;
        if ops::less(&max_discount, &Value::from(0)) {
            continue;
        }
        let mut adjustment_amount = php::intval(&php::round(&[&ops::mul(
            &shipment.call("getAdjustmentsTotal", &[&Value::from("shipping")])?,
            &configuration.item(&Value::from("percentage"))?,
        )?])?);
        if same(&Value::from(0), &adjustment_amount) {
            continue;
        }
        if ops::less(&max_discount, &adjustment_amount) {
            adjustment_amount = max_discount.clone();
        }
        let adjustment = this.call("createAdjustment", &[promotion])?;
        adjustment.call("setAmount", &[&ops::neg(&adjustment_amount)?])?;
        shipment.call("addAdjustment", &[&adjustment])?;
        result = Value::from(true);
    }
    Ok(result)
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
    if !subject.call("hasShipments", &[])?.is_truthy() {
        return Ok(Value::Null);
    }
    for (_, adjustment) in subject
        .call(
            "getAdjustments",
            &[&Value::from("order_shipping_promotion")],
        )?
        .pairs()?
    {
        if same(
            &promotion.call("getCode", &[])?,
            &adjustment.call("getOriginCode", &[])?,
        ) {
            subject.call("removeAdjustment", &[&adjustment])?;
        }
    }
    for (_, shipment) in subject.call("getShipments", &[])?.pairs()? {
        this.call("removePromotionFromShipment", &[promotion, &shipment])?;
    }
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

/// `removePromotionFromShipment()`.
fn remove_promotion_from_shipment(_: &Value, args: &[Value]) -> Outcome {
    let promotion = &args[0];
    let shipment = &args[1];
    for (_, adjustment) in shipment
        .call(
            "getAdjustments",
            &[&Value::from("order_shipping_promotion")],
        )?
        .pairs()?
    {
        if same(
            &promotion.call("getCode", &[])?,
            &adjustment.call("getOriginCode", &[])?,
        ) {
            shipment.call("removeAdjustment", &[&adjustment])?;
        }
    }
    Ok(Value::Null)
}
