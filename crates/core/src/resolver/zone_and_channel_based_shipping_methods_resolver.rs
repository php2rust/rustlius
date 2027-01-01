//! `ZoneAndChannelBasedShippingMethodsResolver`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Resolver/ZoneAndChannelBasedShippingMethodsResolver.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Component\Core\Resolver\ZoneAndChannelBasedShippingMethodsResolver";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Component\Shipping\Resolver\ShippingMethodsResolverInterface"])
.import(&[r"Sylius\Component\Addressing\Matcher\ZoneMatcherInterface", r"Sylius\Component\Core\Repository\ShippingMethodRepositoryInterface", r"Sylius\Component\Shipping\Checker\Eligibility\ShippingMethodEligibilityCheckerInterface", r"Sylius\Component\Shipping\Model\ShippingSubjectInterface"])
.property("private ShippingMethodRepositoryInterface $shippingMethodRepository")
.property("private ZoneMatcherInterface $zoneMatcher")
.property("private ShippingMethodEligibilityCheckerInterface $eligibilityChecker")
.method("__construct(\
                 ShippingMethodRepositoryInterface $shippingMethodRepository, \
                 ZoneMatcherInterface $zoneMatcher, ShippingMethodEligibilityCheckerInterface \
                 $eligibilityChecker)", constructor)
.method("getSupportedMethods(ShippingSubjectInterface $subject): array", get_supported_methods)
.method("supports(ShippingSubjectInterface $subject): bool", supports)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("shippingMethodRepository", args[0].clone())?;
    this.set("zoneMatcher", args[1].clone())?;
    this.set("eligibilityChecker", args[2].clone())?;
    Ok(Value::Null)
}

/// `getSupportedMethods()`.
fn get_supported_methods(this: &Value, args: &[Value]) -> Outcome {
    let subject = &args[0];
    assert::is_instance_of(&[
        subject,
        &Value::from(r"Sylius\Component\Core\Model\ShipmentInterface"),
    ])?;
    assert::is_true(&[&this.call("supports", &[subject])?])?;
    let order = subject.call("getOrder", &[])?;
    let zones = this.get("zoneMatcher")?.call(
        "matchAll",
        &[
            &order.call("getShippingAddress", &[])?,
            &Value::from("shipping"),
        ],
    )?;
    if !zones.is_truthy() {
        return Ok(Value::from(PhpArray::new()));
    }
    let mut methods = Value::from(PhpArray::new());
    let shipping_methods = this.get("shippingMethodRepository")?.call(
        "findEnabledForZonesAndChannel",
        &[&zones, &order.call("getChannel", &[])?],
    )?;
    for (_, shipping_method) in shipping_methods.pairs()? {
        if this
            .get("eligibilityChecker")?
            .call("isEligible", &[subject, &shipping_method])?
            .is_truthy()
        {
            php::assign(&mut methods, &[None], shipping_method.clone())?;
        }
    }
    Ok(methods)
}

/// `supports()`.
fn supports(_: &Value, args: &[Value]) -> Outcome {
    let subject = &args[0];
    Ok(Value::from(
        subject.is_a(r"Sylius\Component\Core\Model\ShipmentInterface")
            && !subject.call("getOrder", &[])?.is_null()
            && !subject
                .call("getOrder", &[])?
                .call("getShippingAddress", &[])?
                .is_null()
            && !subject
                .call("getOrder", &[])?
                .call("getChannel", &[])?
                .is_null(),
    ))
}
