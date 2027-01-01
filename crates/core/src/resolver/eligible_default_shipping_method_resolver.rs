//! `EligibleDefaultShippingMethodResolver`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Resolver/EligibleDefaultShippingMethodResolver.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Resolver\EligibleDefaultShippingMethodResolver";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Component\Shipping\Resolver\DefaultShippingMethodResolverInterface"])
.import(&[r"Sylius\Component\Addressing\Matcher\ZoneMatcherInterface", r"Sylius\Component\Core\Model\AddressInterface", r"Sylius\Component\Core\Model\ChannelInterface", r"Sylius\Component\Core\Repository\ShippingMethodRepositoryInterface", r"Sylius\Component\Shipping\Checker\Eligibility\ShippingMethodEligibilityCheckerInterface", r"Sylius\Component\Shipping\Model\ShipmentInterface", r"Sylius\Component\Shipping\Model\ShippingMethodInterface"])
.property("private ShippingMethodRepositoryInterface $shippingMethodRepository")
.property("private ShippingMethodEligibilityCheckerInterface $shippingMethodEligibilityChecker")
.property("private ZoneMatcherInterface $zoneMatcher")
.method("__construct(\
                 ShippingMethodRepositoryInterface $shippingMethodRepository, \
                 ShippingMethodEligibilityCheckerInterface $shippingMethodEligibilityChecker, \
                 ZoneMatcherInterface $zoneMatcher)", constructor)
.method("getDefaultShippingMethod(ShipmentInterface $shipment): ShippingMethodInterface", get_default_shipping_method)
.method("private getShippingMethods(\
                 ChannelInterface $channel, ?AddressInterface $address): array", get_shipping_methods)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("shippingMethodRepository", args[0].clone())?;
    this.set("shippingMethodEligibilityChecker", args[1].clone())?;
    this.set("zoneMatcher", args[2].clone())?;
    Ok(Value::Null)
}

/// `getDefaultShippingMethod()`.
fn get_default_shipping_method(this: &Value, args: &[Value]) -> Outcome {
    let shipment = &args[0];
    assert::is_instance_of(&[
        shipment,
        &Value::from(r"Sylius\Component\Core\Model\ShipmentInterface"),
    ])?;
    let order = shipment.call("getOrder", &[])?;
    let channel = order.call("getChannel", &[])?;
    let shipping_methods = this.call(
        "getShippingMethods",
        &[&channel, &order.call("getShippingAddress", &[])?],
    )?;
    for (_, shipping_method) in shipping_methods.pairs()? {
        if this
            .get("shippingMethodEligibilityChecker")?
            .call("isEligible", &[shipment, &shipping_method])?
            .is_truthy()
        {
            return Ok(shipping_method);
        }
    }
    Err(php::exception(
        r"Sylius\Component\Shipping\Exception\UnresolvedDefaultShippingMethodException",
        &[],
    )?)
}

/// `getShippingMethods()`.
fn get_shipping_methods(this: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    let address = &args[1];
    if address.is_null() {
        return this
            .get("shippingMethodRepository")?
            .call("findEnabledForChannel", &[channel]);
    }
    let zones = this.get("zoneMatcher")?.call("matchAll", &[address])?;
    this.get("shippingMethodRepository")?
        .call("findEnabledForZonesAndChannel", &[&zones, channel])
}
