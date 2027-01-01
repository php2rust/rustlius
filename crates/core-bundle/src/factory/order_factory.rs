//! `OrderFactory`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Factory/OrderFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Factory\OrderFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\CoreBundle\Factory\OrderFactoryInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .import(&[
            r"Sylius\Component\Core\Model\AddressInterface",
            r"Sylius\Component\Core\Model\ChannelInterface",
            r"Sylius\Component\Core\Model\CustomerInterface",
            r"Sylius\Component\Core\Model\OrderInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .property("private FactoryInterface $decoratedFactory")
        .method(
            "__construct(FactoryInterface $decoratedFactory)",
            constructor,
        )
        .method("createNew(): OrderInterface", create_new)
        .method(
            "createNewCart(\
                 ChannelInterface $channel, ?CustomerInterface $customer, string $localeCode, \
                 ?string $tokenValue = null): OrderInterface",
            create_new_cart,
        )
        .method(
            "private getDefaultAddress(CustomerInterface $customer): ?AddressInterface",
            get_default_address,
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
    let order = this.get("decoratedFactory")?.call("createNew", &[])?;
    Ok(order)
}

/// `createNewCart()`.
fn create_new_cart(this: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    let customer = &args[1];
    let locale_code = &args[2];
    let token_value = &args[3];
    let cart = this.call("createNew", &[])?;
    cart.call("setState", &[&Value::from("cart")])?;
    cart.call("setChannel", &[channel])?;
    cart.call("setLocaleCode", &[locale_code])?;
    cart.call(
        "setCurrencyCode",
        &[&channel.call("getBaseCurrency", &[])?.call("getCode", &[])?],
    )?;
    if !token_value.is_null() {
        cart.call("setTokenValue", &[token_value])?;
    }
    if !customer.is_null() {
        cart.call("setCustomerWithAuthorization", &[customer])?;
        cart.call(
            "setBillingAddress",
            &[&this.call("getDefaultAddress", &[customer])?],
        )?;
    }
    Ok(cart)
}

/// `getDefaultAddress()`.
fn get_default_address(_: &Value, args: &[Value]) -> Outcome {
    let customer = &args[0];
    let default_address = customer.call("getDefaultAddress", &[])?;
    if !default_address.is_null() {
        let cloned_address = php::clone(&default_address)?;
        cloned_address.call("setCustomer", &[&Value::Null])?;
        return Ok(cloned_address);
    }
    Ok(Value::Null)
}
