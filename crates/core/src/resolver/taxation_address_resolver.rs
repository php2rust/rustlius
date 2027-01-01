//! `TaxationAddressResolver`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Resolver/TaxationAddressResolver.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Resolver\TaxationAddressResolver";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Core\Resolver\TaxationAddressResolverInterface"])
        .import(&[
            r"Sylius\Component\Core\Model\AddressInterface",
            r"Sylius\Component\Core\Model\OrderInterface",
        ])
        .property("private bool $shippingAddressBasedTaxation")
        .method(
            "__construct(bool $shippingAddressBasedTaxation)",
            constructor,
        )
        .method(
            "getTaxationAddressFromOrder(OrderInterface $order): ?AddressInterface",
            get_taxation_address_from_order,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("shippingAddressBasedTaxation", args[0].clone())?;
    Ok(Value::Null)
}

/// `getTaxationAddressFromOrder()`.
fn get_taxation_address_from_order(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    if this.get("shippingAddressBasedTaxation")?.is_truthy() {
        return order.call("getShippingAddress", &[]);
    }
    order.call("getBillingAddress", &[])
}
