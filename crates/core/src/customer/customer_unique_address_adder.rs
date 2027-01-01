//! `CustomerUniqueAddressAdder`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Customer/CustomerUniqueAddressAdder.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Customer\CustomerUniqueAddressAdder";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Core\Customer\CustomerAddressAdderInterface"])
        .import(&[
            r"Sylius\Component\Addressing\Comparator\AddressComparatorInterface",
            r"Sylius\Component\Core\Model\AddressInterface",
            r"Sylius\Component\Core\Model\CustomerInterface",
        ])
        .property("private AddressComparatorInterface $addressComparator")
        .method(
            "__construct(AddressComparatorInterface $addressComparator)",
            constructor,
        )
        .method(
            "add(CustomerInterface $customer, AddressInterface $address): void",
            add,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("addressComparator", args[0].clone())?;
    Ok(Value::Null)
}

/// `add()`.
fn add(this: &Value, args: &[Value]) -> Outcome {
    let customer = &args[0];
    let address = &args[1];
    for (_, customer_address) in customer.call("getAddresses", &[])?.pairs()? {
        if this
            .get("addressComparator")?
            .call("equal", &[&customer_address, address])?
            .is_truthy()
        {
            return Ok(Value::Null);
        }
    }
    customer.call("addAddress", &[address])?;
    Ok(Value::Null)
}
