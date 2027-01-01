//! `ZoneEligibilityChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Shipping/Checker/Eligibility/ZoneEligibilityChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Component\Core\Shipping\Checker\Eligibility\ZoneEligibilityChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Component\Shipping\Checker\Eligibility\ShippingMethodEligibilityCheckerInterface"])
.import(&[r"Sylius\Component\Addressing\Matcher\ZoneMatcherInterface", r"Sylius\Component\Shipping\Model\ShippingMethodInterface", r"Sylius\Component\Shipping\Model\ShippingSubjectInterface"])
.property("private ZoneMatcherInterface $zoneMatcher")
.method("__construct(ZoneMatcherInterface $zoneMatcher)", constructor)
.method("isEligible(\
                 ShippingSubjectInterface $shippingSubject, ShippingMethodInterface \
                 $shippingMethod): bool", is_eligible)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("zoneMatcher", args[0].clone())?;
    Ok(Value::Null)
}

/// `isEligible()`.
fn is_eligible(this: &Value, args: &[Value]) -> Outcome {
    let shipping_subject = &args[0];
    let shipping_method = &args[1];
    assert::is_instance_of(&[
        shipping_method,
        &Value::from(r"Sylius\Component\Core\Model\ShippingMethodInterface"),
    ])?;
    if !shipping_subject.is_a(r"Sylius\Component\Core\Model\ShipmentInterface") {
        return Ok(Value::from(true));
    }
    let shipping_address = match shipping_subject.call("getOrder", &[])? {
        Value::Null => Value::Null,
        object => object.call("getShippingAddress", &[])?,
    };
    if shipping_address.is_null() {
        return Ok(Value::from(true));
    }
    let zones = this
        .get("zoneMatcher")?
        .call("matchAll", &[&shipping_address, &Value::from("shipping")])?;
    let shipping_method_zone = shipping_method.call("getZone", &[])?;
    for (_, zone) in zones.pairs()? {
        if same(
            &zone.call("getCode", &[])?,
            &shipping_method_zone.call("getCode", &[])?,
        ) {
            return Ok(Value::from(true));
        }
    }
    Ok(Value::from(false))
}
