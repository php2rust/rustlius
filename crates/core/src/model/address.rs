//! `Address`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Model/Address.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Model\Address";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Component\Addressing\Model\Address")
        .implements(&[
            r"Sylius\Component\Core\Model\AddressInterface",
            r"Sylius\Component\Customer\Model\CustomerAwareInterface",
        ])
        .property("protected $customer")
        .getter(
            r"getCustomer(): ?\Sylius\Component\Customer\Model\CustomerInterface",
            "customer",
        )
        .method(
            r"setCustomer(?\Sylius\Component\Customer\Model\CustomerInterface $customer): void",
            set_customer,
        )
        .register();
}

/// `setCustomer()`.
fn set_customer(this: &Value, args: &[Value]) -> Outcome {
    let customer = &args[0];
    assert::null_or_is_instance_of(&[
        customer,
        &Value::from(r"Sylius\Component\Core\Model\CustomerInterface"),
    ])?;
    this.set("customer", customer.clone())?;
    Ok(Value::Null)
}
