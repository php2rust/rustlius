//! `OrderShipmentTaxesApplicator`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Taxation/Applicator/OrderShipmentTaxesApplicator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Taxation\Applicator\OrderShipmentTaxesApplicator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Core\Taxation\Applicator\OrderTaxesApplicatorInterface"])
        .import(&[
            r"Sylius\Component\Addressing\Model\ZoneInterface",
            r"Sylius\Component\Core\Model\OrderInterface",
            r"Sylius\Component\Core\Model\ShipmentInterface",
            r"Sylius\Component\Core\Model\ShippingMethodInterface",
            r"Sylius\Component\Core\Model\TaxRateInterface",
            r"Sylius\Component\Order\Factory\AdjustmentFactoryInterface",
            r"Sylius\Component\Taxation\Calculator\CalculatorInterface",
            r"Sylius\Component\Taxation\Resolver\TaxRateResolverInterface",
        ])
        .property("private CalculatorInterface $calculator")
        .property("private AdjustmentFactoryInterface $adjustmentFactory")
        .property("private TaxRateResolverInterface $taxRateResolver")
        .method(
            "__construct(\
                 CalculatorInterface $calculator, AdjustmentFactoryInterface \
                 $adjustmentFactory, TaxRateResolverInterface $taxRateResolver)",
            constructor,
        )
        .method(
            "apply(OrderInterface $order, ZoneInterface $zone): void",
            apply,
        )
        .method(
            "private addAdjustment(\
                 ShipmentInterface $shipment, int $taxAmount, TaxRateInterface $taxRate, \
                 ShippingMethodInterface $shippingMethod): void",
            add_adjustment,
        )
        .method(
            "private getShippingMethod(ShipmentInterface $shipment): ShippingMethodInterface",
            get_shipping_method,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("calculator", args[0].clone())?;
    this.set("adjustmentFactory", args[1].clone())?;
    this.set("taxRateResolver", args[2].clone())?;
    Ok(Value::Null)
}

/// `apply()`.
fn apply(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    let zone = &args[1];
    if same(&Value::from(0), &order.call("getShippingTotal", &[])?) {
        return Ok(Value::Null);
    }
    if !order.call("hasShipments", &[])?.is_truthy() {
        return Err(php::exception(
            "LogicException",
            &[&Value::from("Order should have at least one shipment.")],
        )?);
    }
    for (_, shipment) in order.call("getShipments", &[])?.pairs()? {
        let shipping_method = this.call("getShippingMethod", &[&shipment])?;
        let tax_rate = this.get("taxRateResolver")?.call(
            "resolve",
            &[
                &shipping_method,
                &Value::from(php_array!["zone" => zone.clone()]),
            ],
        )?;
        if tax_rate.is_null() {
            continue;
        }
        let tax_amount = this.get("calculator")?.call(
            "calculate",
            &[&shipment.call("getAdjustmentsTotal", &[])?, &tax_rate],
        )?;
        if same(&Value::from(0.0), &tax_amount) {
            continue;
        }
        this.call(
            "addAdjustment",
            &[
                &shipment,
                &php::intval(&tax_amount),
                &tax_rate,
                &shipping_method,
            ],
        )?;
    }
    Ok(Value::Null)
}

/// `addAdjustment()`.
fn add_adjustment(this: &Value, args: &[Value]) -> Outcome {
    let shipment = &args[0];
    let tax_amount = &args[1];
    let tax_rate = &args[2];
    let shipping_method = &args[3];
    shipment.call("addAdjustment", &[&this.get("adjustmentFactory")?.call("createWithData", &[&Value::from("tax"), &tax_rate.call("getLabel", &[])?, tax_amount, &tax_rate.call("isIncludedInPrice", &[])?, &Value::from(php_array!["shippingMethodCode" => shipping_method.call("getCode", &[])?, "shippingMethodName" => shipping_method.call("getName", &[])?, "taxRateCode" => tax_rate.call("getCode", &[])?, "taxRateName" => tax_rate.call("getName", &[])?, "taxRateAmount" => tax_rate.call("getAmount", &[])?])])?])?;
    Ok(Value::Null)
}

/// `getShippingMethod()`.
fn get_shipping_method(_: &Value, args: &[Value]) -> Outcome {
    let shipment = &args[0];
    let method = shipment.call("getMethod", &[])?;
    assert::is_instance_of(&[
        &method,
        &Value::from(r"Sylius\Component\Core\Model\ShippingMethodInterface"),
    ])?;
    Ok(method)
}
