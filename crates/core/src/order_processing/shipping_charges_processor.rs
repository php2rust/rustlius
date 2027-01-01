//! `ShippingChargesProcessor`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/OrderProcessing/ShippingChargesProcessor.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\OrderProcessing\ShippingChargesProcessor";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Order\Processor\OrderProcessorInterface"])
        .import(&[
            r"Sylius\Component\Order\Model\OrderInterface",
            r"Sylius\Component\Shipping\Calculator\DelegatingCalculatorInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .property("private FactoryInterface $adjustmentFactory")
        .property("private DelegatingCalculatorInterface $shippingChargesCalculator")
        .method(
            "__construct(\
                 FactoryInterface $adjustmentFactory, DelegatingCalculatorInterface \
                 $shippingChargesCalculator)",
            constructor,
        )
        .method("process(OrderInterface $order): void", process)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("adjustmentFactory", args[0].clone())?;
    this.set("shippingChargesCalculator", args[1].clone())?;
    Ok(Value::Null)
}

/// `process()`.
fn process(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    assert::is_instance_of(&[
        order,
        &Value::from(r"Sylius\Component\Core\Model\OrderInterface"),
    ])?;
    if !order.call("canBeProcessed", &[])?.is_truthy() {
        return Ok(Value::Null);
    }
    for (_, shipment) in order.call("getShipments", &[])?.pairs()? {
        shipment.call("removeAdjustments", &[&Value::from("shipping")])?;
        match php::attempt(|| {
            let shipping_charge = this
                .get("shippingChargesCalculator")?
                .call("calculate", &[&shipment])?;
            let shipping_method = shipment.call("getMethod", &[])?;
            let adjustment = this.get("adjustmentFactory")?.call("createNew", &[])?;
            adjustment.call("setType", &[&Value::from("shipping")])?;
            adjustment.call("setAmount", &[&shipping_charge])?;
            adjustment.call("setLabel", &[&shipping_method.call("getName", &[])?])?;
            adjustment.call("setDetails", &[&Value::from(php_array!["shippingMethodCode" => shipping_method.call("getCode", &[])?, "shippingMethodName" => shipping_method.call("getName", &[])?])])?;
            shipment.call("addAdjustment", &[&adjustment])?;
            Ok(())
        }) {
            Ok(()) => {}
            Err(thrown)
                if php::is_thrown(
                    &thrown,
                    &[r"Sylius\Component\Shipping\Calculator\UndefinedShippingMethodException"],
                ) => {}
            Err(thrown) => return Err(thrown),
        }
    }
    Ok(Value::Null)
}
