//! `ShopUser`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Model/ShopUser.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Model\ShopUser";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Component\User\Model\User")
        .implements(&[
            r"Sylius\Component\Core\Model\ShopUserInterface",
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
        .method("getEmail(): ?string", get_email)
        .method("setEmail(?string $email): void", set_email)
        .method("getEmailCanonical(): ?string", get_email_canonical)
        .method(
            "setEmailCanonical(?string $emailCanonical): void",
            set_email_canonical,
        )
        .register();
}

/// `setCustomer()`.
fn set_customer(this: &Value, args: &[Value]) -> Outcome {
    let customer = &args[0];
    if same(&this.get("customer")?, customer) {
        return Ok(Value::Null);
    }
    let previous_customer = this.get("customer")?;
    this.set("customer", customer.clone())?;
    if previous_customer.is_a(r"Sylius\Component\Core\Model\CustomerInterface") {
        previous_customer.call("setUser", &[&Value::Null])?;
    }
    if customer.is_a(r"Sylius\Component\Core\Model\CustomerInterface") {
        customer.call("setUser", &[this])?;
    }
    Ok(Value::Null)
}

/// `getEmail()`.
fn get_email(this: &Value, _: &[Value]) -> Outcome {
    if this.get("customer")?.is_null() {
        return Ok(Value::Null);
    }
    this.get("customer")?.call("getEmail", &[])
}

/// `setEmail()`.
fn set_email(this: &Value, args: &[Value]) -> Outcome {
    let email = &args[0];
    if this.get("customer")?.is_null() {
        return Err(resource::exception::unexpected_type(&[
            &this.get("customer")?,
            &Value::from(r"Sylius\Component\Customer\Model\CustomerInterface"),
        ])?);
    }
    this.get("customer")?.call("setEmail", &[email])?;
    Ok(Value::Null)
}

/// `getEmailCanonical()`.
fn get_email_canonical(this: &Value, _: &[Value]) -> Outcome {
    if this.get("customer")?.is_null() {
        return Ok(Value::Null);
    }
    this.get("customer")?.call("getEmailCanonical", &[])
}

/// `setEmailCanonical()`.
fn set_email_canonical(this: &Value, args: &[Value]) -> Outcome {
    let email_canonical = &args[0];
    if this.get("customer")?.is_null() {
        return Err(resource::exception::unexpected_type(&[
            &this.get("customer")?,
            &Value::from(r"Sylius\Component\Customer\Model\CustomerInterface"),
        ])?);
    }
    this.get("customer")?
        .call("setEmailCanonical", &[email_canonical])?;
    Ok(Value::Null)
}
