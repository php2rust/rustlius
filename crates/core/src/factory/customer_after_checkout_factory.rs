//! `CustomerAfterCheckoutFactory`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Factory/CustomerAfterCheckoutFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Factory\CustomerAfterCheckoutFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Core\Factory\CustomerAfterCheckoutFactoryInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .import(&[
            r"Sylius\Component\Core\Model\CustomerInterface",
            r"Sylius\Component\Core\Model\OrderInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .property("private FactoryInterface $baseCustomerFactory")
        .method(
            "__construct(FactoryInterface $baseCustomerFactory)",
            constructor,
        )
        .method("createNew(): CustomerInterface", create_new)
        .method(
            "createAfterCheckout(OrderInterface $order): CustomerInterface",
            create_after_checkout,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("baseCustomerFactory", args[0].clone())?;
    Ok(Value::Null)
}

/// `createNew()`.
fn create_new(this: &Value, _: &[Value]) -> Outcome {
    this.get("baseCustomerFactory")?.call("createNew", &[])
}

/// `createAfterCheckout()`.
fn create_after_checkout(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    let guest = order.call("getCustomer", &[])?;
    let address = order.call("getBillingAddress", &[])?;
    let customer = this.call("createNew", &[])?;
    customer.call("setEmail", &[&guest.call("getEmail", &[])?])?;
    customer.call("setFirstName", &[&address.call("getFirstName", &[])?])?;
    customer.call("setLastName", &[&address.call("getLastName", &[])?])?;
    customer.call("setPhoneNumber", &[&address.call("getPhoneNumber", &[])?])?;
    Ok(customer)
}
