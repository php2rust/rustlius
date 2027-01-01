//! `Customer`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Model/Customer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Model\Customer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Component\Customer\Model\Customer")
        .implements(&[
            r"Sylius\Component\Core\Model\CustomerInterface",
            r"Sylius\Component\Review\Model\ReviewerInterface",
            r"Sylius\Component\Core\Model\ProductReviewerInterface",
            r"Sylius\Component\User\Model\UserAwareInterface",
        ])
        .import(&[
            r"Doctrine\Common\Collections\Collection",
            r"Sylius\Component\User\Model\UserInterface",
        ])
        .property("protected $orders")
        .property("protected $defaultAddress")
        .property("protected $addresses")
        .property("protected $user")
        .method("__construct()", constructor)
        .getter("getOrders(): Collection", "orders")
        .getter("getDefaultAddress(): ?AddressInterface", "defaultAddress")
        .method(
            "setDefaultAddress(?AddressInterface $defaultAddress): void",
            set_default_address,
        )
        .method("addAddress(AddressInterface $address): void", add_address)
        .method(
            "removeAddress(AddressInterface $address): void",
            remove_address,
        )
        .contains("hasAddress(AddressInterface $address): bool", "addresses")
        .getter("getAddresses(): Collection", "addresses")
        .getter("getUser(): ?UserInterface", "user")
        .method("setUser(?UserInterface $user): void", set_user)
        .method("hasUser(): bool", has_user)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.call_of(
        r"Sylius\Component\Customer\Model\Customer",
        "__construct",
        &[],
    )?;
    this.set("orders", collection::empty())?;
    this.set("addresses", collection::empty())?;
    Ok(Value::Null)
}

/// `setDefaultAddress()`.
fn set_default_address(this: &Value, args: &[Value]) -> Outcome {
    let default_address = &args[0];
    this.set("defaultAddress", default_address.clone())?;
    if !default_address.is_null() {
        this.call("addAddress", &[default_address])?;
    }
    Ok(Value::Null)
}

/// `addAddress()`.
fn add_address(this: &Value, args: &[Value]) -> Outcome {
    let address = &args[0];
    if !this.call("hasAddress", &[address])?.is_truthy() {
        this.assign_item("addresses", &[None], address.clone())?;
        address.call("setCustomer", &[this])?;
    }
    Ok(Value::Null)
}

/// `removeAddress()`.
fn remove_address(this: &Value, args: &[Value]) -> Outcome {
    let address = &args[0];
    this.get("addresses")?.call("removeElement", &[address])?;
    address.call("setCustomer", &[&Value::Null])?;
    Ok(Value::Null)
}

/// `setUser()`.
fn set_user(this: &Value, args: &[Value]) -> Outcome {
    let user = &args[0];
    if same(&this.get("user")?, user) {
        return Ok(Value::Null);
    }
    assert::null_or_is_instance_of(&[
        user,
        &Value::from(r"Sylius\Component\Core\Model\ShopUserInterface"),
    ])?;
    let previous_user = this.get("user")?;
    this.set("user", user.clone())?;
    if previous_user.is_a(r"Sylius\Component\Core\Model\ShopUserInterface") {
        previous_user.call("setCustomer", &[&Value::Null])?;
    }
    if user.is_a(r"Sylius\Component\Core\Model\ShopUserInterface") {
        user.call("setCustomer", &[this])?;
    }
    Ok(Value::Null)
}

/// `hasUser()`.
fn has_user(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(!this.get("user")?.is_null()))
}
