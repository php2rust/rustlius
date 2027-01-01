//! `ShopBasedCartContext`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Cart/Context/ShopBasedCartContext.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Cart\Context\ShopBasedCartContext";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Order\Context\ResettableCartContextInterface",
            r"Symfony\Contracts\Service\ResetInterface",
            r"Sylius\Component\Order\Context\CartContextInterface",
        ])
        .import(&[
            r"Sylius\Component\Core\Cart\Resolver\CreatedByGuestFlagResolverInterface",
            r"Sylius\Component\Core\Context\ShopperContextInterface",
            r"Sylius\Component\Core\Model\CustomerInterface",
            r"Sylius\Component\Core\Model\OrderInterface",
            r"Sylius\Component\Order\Context\CartContextInterface",
        ])
        .property("private ?OrderInterface $cart = null")
        .property("private CartContextInterface $cartContext")
        .property("private ShopperContextInterface $shopperContext")
        .property("private CreatedByGuestFlagResolverInterface $createdByGuestFlagResolver")
        .method(
            "__construct(\
                 CartContextInterface $cartContext, ShopperContextInterface $shopperContext, \
                 CreatedByGuestFlagResolverInterface $createdByGuestFlagResolver)",
            constructor,
        )
        .method(
            r"getCart(): \Sylius\Component\Order\Model\OrderInterface",
            get_cart,
        )
        .method("reset(): void", reset)
        .method(
            "private setCustomerAndAddressOnCart(\
                 OrderInterface $cart, CustomerInterface $customer): void",
            set_customer_and_address_on_cart,
        )
        .method(
            "private setCustomer(OrderInterface $cart, CustomerInterface $customer): void",
            set_customer,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("cartContext", args[0].clone())?;
    this.set("shopperContext", args[1].clone())?;
    this.set("createdByGuestFlagResolver", args[2].clone())?;
    Ok(Value::Null)
}

/// `getCart()`.
fn get_cart(this: &Value, _: &[Value]) -> Outcome {
    if !this.get("cart")?.is_null() {
        return this.get("cart");
    }
    let cart = this.get("cartContext")?.call("getCart", &[])?;
    assert::is_instance_of(&[
        &cart,
        &Value::from(r"Sylius\Component\Core\Model\OrderInterface"),
    ])?;
    match php::attempt(|| {
        let channel = this.get("shopperContext")?.call("getChannel", &[])?;
        cart.call("setChannel", &[&channel])?;
        cart.call(
            "setCurrencyCode",
            &[&channel.call("getBaseCurrency", &[])?.call("getCode", &[])?],
        )?;
        cart.call(
            "setLocaleCode",
            &[&this.get("shopperContext")?.call("getLocaleCode", &[])?],
        )?;
        Ok(())
    }) {
        Ok(()) => {}
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[
                    r"Sylius\Component\Channel\Context\ChannelNotFoundException",
                    r"Sylius\Component\Currency\Context\CurrencyNotFoundException",
                    r"Sylius\Component\Locale\Context\LocaleNotFoundException",
                ],
            ) =>
        {
            let exception = php::caught(thrown);
            return Err(php::exception(
                r"Sylius\Component\Order\Context\CartNotFoundException",
                &[
                    &Value::from("Sylius was not able to prepare the cart."),
                    &exception,
                ],
            )?);
        }
        Err(thrown) => return Err(thrown),
    }
    let customer = this.get("shopperContext")?.call("getCustomer", &[])?;
    if !customer.is_null() {
        this.call("setCustomerAndAddressOnCart", &[&cart, &customer])?;
    }
    this.set("cart", cart.clone())?;
    Ok(cart)
}

/// `reset()`.
fn reset(this: &Value, _: &[Value]) -> Outcome {
    this.set("cart", Value::Null)?;
    Ok(Value::Null)
}

/// `setCustomerAndAddressOnCart()`.
fn set_customer_and_address_on_cart(this: &Value, args: &[Value]) -> Outcome {
    let cart = &args[0];
    let customer = &args[1];
    this.call("setCustomer", &[cart, customer])?;
    let default_address = customer.call("getDefaultAddress", &[])?;
    if !default_address.is_null() {
        let cloned_address = php::clone(&default_address)?;
        cloned_address.call("setCustomer", &[&Value::Null])?;
        cart.call("setBillingAddress", &[&cloned_address])?;
    }
    Ok(Value::Null)
}

/// `setCustomer()`.
fn set_customer(this: &Value, args: &[Value]) -> Outcome {
    let cart = &args[0];
    let customer = &args[1];
    if !this
        .get("createdByGuestFlagResolver")?
        .call("resolveFlag", &[])?
        .is_truthy()
    {
        cart.call("setCustomerWithAuthorization", &[customer])?;
        return Ok(Value::Null);
    }
    cart.call("setCustomer", &[customer])?;
    Ok(Value::Null)
}
