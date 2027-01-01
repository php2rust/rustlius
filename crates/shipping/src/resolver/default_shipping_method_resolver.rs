//! `DefaultShippingMethodResolver`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Shipping/Resolver/DefaultShippingMethodResolver.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Shipping\Resolver\DefaultShippingMethodResolver";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Shipping\Resolver\DefaultShippingMethodResolverInterface"])
        .import(&[
            r"Sylius\Component\Shipping\Model\ShipmentInterface",
            r"Sylius\Component\Shipping\Model\ShippingMethodInterface",
            r"Sylius\Component\Shipping\Repository\ShippingMethodRepositoryInterface",
        ])
        .property("private ShippingMethodRepositoryInterface $shippingMethodRepository")
        .method(
            "__construct(ShippingMethodRepositoryInterface $shippingMethodRepository)",
            constructor,
        )
        .method(
            "getDefaultShippingMethod(ShipmentInterface $shipment): ShippingMethodInterface",
            get_default_shipping_method,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("shippingMethodRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `getDefaultShippingMethod()`.
fn get_default_shipping_method(this: &Value, _: &[Value]) -> Outcome {
    let shipping_methods = this
        .get("shippingMethodRepository")?
        .call("findBy", &[&Value::from(php_array!["enabled" => true])])?;
    if !shipping_methods.is_truthy() {
        return Err(php::exception(
            r"Sylius\Component\Shipping\Exception\UnresolvedDefaultShippingMethodException",
            &[],
        )?);
    }
    let shipping_method = shipping_methods.item(&Value::from(0))?;
    assert::is_instance_of(&[
        &shipping_method,
        &Value::from(r"Sylius\Component\Shipping\Model\ShippingMethodInterface"),
    ])?;
    Ok(shipping_method)
}
