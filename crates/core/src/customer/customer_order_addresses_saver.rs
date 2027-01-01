//! `CustomerOrderAddressesSaver`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Customer/CustomerOrderAddressesSaver.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Customer\CustomerOrderAddressesSaver";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Core\Customer\OrderAddressesSaverInterface"])
        .import(&[
            r"Sylius\Component\Core\Model\AddressInterface",
            r"Sylius\Component\Core\Model\CustomerInterface",
            r"Sylius\Component\Core\Model\OrderInterface",
        ])
        .property("private CustomerAddressAdderInterface $addressAdder")
        .method(
            "__construct(CustomerAddressAdderInterface $addressAdder)",
            constructor,
        )
        .method("saveAddresses(OrderInterface $order): void", save_addresses)
        .method(
            "private addAddress(CustomerInterface $customer, ?AddressInterface $address): void",
            add_address,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("addressAdder", args[0].clone())?;
    Ok(Value::Null)
}

/// `saveAddresses()`.
fn save_addresses(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    let customer = order.call("getCustomer", &[])?;
    if customer.call("getUser", &[])?.is_null() {
        return Ok(Value::Null);
    }
    this.call(
        "addAddress",
        &[&customer, &order.call("getBillingAddress", &[])?],
    )?;
    this.call(
        "addAddress",
        &[&customer, &order.call("getShippingAddress", &[])?],
    )?;
    Ok(Value::Null)
}

/// `addAddress()`.
fn add_address(this: &Value, args: &[Value]) -> Outcome {
    let customer = &args[0];
    let address = &args[1];
    if !address.is_null() {
        this.get("addressAdder")?
            .call("add", &[customer, &php::clone(address)?])?;
    }
    Ok(Value::Null)
}
