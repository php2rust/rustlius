//! `OrderShippingMethodSelectionRequirementChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Checker/OrderShippingMethodSelectionRequirementChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Component\Core\Checker\OrderShippingMethodSelectionRequirementChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Component\Core\Checker\OrderShippingMethodSelectionRequirementCheckerInterface"])
.import(&[r"Sylius\Component\Core\Model\OrderInterface", r"Sylius\Component\Shipping\Resolver\ShippingMethodsResolverInterface"])
.property("private ShippingMethodsResolverInterface $shippingMethodsResolver")
.method("__construct(ShippingMethodsResolverInterface $shippingMethodsResolver)", constructor)
.method("isShippingMethodSelectionRequired(OrderInterface $order): bool", is_shipping_method_selection_required)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("shippingMethodsResolver", args[0].clone())?;
    Ok(Value::Null)
}

/// `isShippingMethodSelectionRequired()`.
fn is_shipping_method_selection_required(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    if !order.call("isShippingRequired", &[])?.is_truthy() {
        return Ok(Value::from(false));
    }
    if !order.call("hasShipments", &[])?.is_truthy() {
        return Ok(Value::from(true));
    }
    if !order
        .call("getChannel", &[])?
        .call("isSkippingShippingStepAllowed", &[])?
        .is_truthy()
    {
        return Ok(Value::from(true));
    }
    for (_, shipment) in order.call("getShipments", &[])?.pairs()? {
        if !same(
            &Value::from(1),
            &php::count(&[&this
                .get("shippingMethodsResolver")?
                .call("getSupportedMethods", &[&shipment])?])?,
        ) {
            return Ok(Value::from(true));
        }
    }
    Ok(Value::from(false))
}
