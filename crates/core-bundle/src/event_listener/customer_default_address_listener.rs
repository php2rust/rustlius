//! `CustomerDefaultAddressListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/EventListener/CustomerDefaultAddressListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\EventListener\CustomerDefaultAddressListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Component\Core\Model\AddressInterface",
            r"Sylius\Resource\Symfony\EventDispatcher\GenericEvent",
        ])
        .method("preCreate(GenericEvent $event): void", pre_create)
        .method(
            "private setAddressAsDefault(AddressInterface $address): void",
            set_address_as_default,
        )
        .register();
}

/// `preCreate()`.
fn pre_create(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let address = event.call("getSubject", &[])?;
    assert::is_instance_of(&[
        &address,
        &Value::from(r"Sylius\Component\Core\Model\AddressInterface"),
    ])?;
    this.call("setAddressAsDefault", &[&address])?;
    Ok(Value::Null)
}

/// `setAddressAsDefault()`.
fn set_address_as_default(_: &Value, args: &[Value]) -> Outcome {
    let address = &args[0];
    if !address.call("getId", &[])?.is_null() {
        return Ok(Value::Null);
    }
    let customer = address.call("getCustomer", &[])?;
    if !customer.is_null() && customer.call("getDefaultAddress", &[])?.is_null() {
        customer.call("setDefaultAddress", &[address])?;
    }
    Ok(Value::Null)
}
