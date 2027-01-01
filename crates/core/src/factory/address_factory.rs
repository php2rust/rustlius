//! `AddressFactory`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Factory/AddressFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Factory\AddressFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Core\Factory\AddressFactoryInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .import(&[
            r"Sylius\Component\Core\Model\AddressInterface",
            r"Sylius\Component\Core\Model\CustomerInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .property("private FactoryInterface $decoratedFactory")
        .method(
            "__construct(FactoryInterface $decoratedFactory)",
            constructor,
        )
        .method("createNew(): AddressInterface", create_new)
        .method(
            "createForCustomer(CustomerInterface $customer): AddressInterface",
            create_for_customer,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("decoratedFactory", args[0].clone())?;
    Ok(Value::Null)
}

/// `createNew()`.
fn create_new(this: &Value, _: &[Value]) -> Outcome {
    this.get("decoratedFactory")?.call("createNew", &[])
}

/// `createForCustomer()`.
fn create_for_customer(this: &Value, args: &[Value]) -> Outcome {
    let customer = &args[0];
    let address = this.get("decoratedFactory")?.call("createNew", &[])?;
    address.call("setCustomer", &[customer])?;
    Ok(address)
}
