//! `ShopperContext`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Context/ShopperContext.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Context\ShopperContext";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Core\Context\ShopperContextInterface",
            r"Sylius\Component\Customer\Context\CustomerContextInterface",
            r"Sylius\Component\Locale\Context\LocaleContextInterface",
            r"Sylius\Component\Currency\Context\CurrencyContextInterface",
            r"Sylius\Component\Channel\Context\ChannelContextInterface",
        ])
        .import(&[
            r"Sylius\Component\Channel\Context\ChannelContextInterface",
            r"Sylius\Component\Channel\Model\ChannelInterface",
            r"Sylius\Component\Currency\Context\CurrencyContextInterface",
            r"Sylius\Component\Customer\Context\CustomerContextInterface",
            r"Sylius\Component\Customer\Model\CustomerInterface",
            r"Sylius\Component\Locale\Context\LocaleContextInterface",
        ])
        .property("private ChannelContextInterface $channelContext")
        .property("private CurrencyContextInterface $currencyContext")
        .property("private LocaleContextInterface $localeContext")
        .property("private CustomerContextInterface $customerContext")
        .method(
            "__construct(\
                 ChannelContextInterface $channelContext, CurrencyContextInterface \
                 $currencyContext, LocaleContextInterface $localeContext, \
                 CustomerContextInterface $customerContext)",
            constructor,
        )
        .method("getChannel(): ChannelInterface", get_channel)
        .method("getCurrencyCode(): string", get_currency_code)
        .method("getLocaleCode(): string", get_locale_code)
        .method("getCustomer(): ?CustomerInterface", get_customer)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("channelContext", args[0].clone())?;
    this.set("currencyContext", args[1].clone())?;
    this.set("localeContext", args[2].clone())?;
    this.set("customerContext", args[3].clone())?;
    Ok(Value::Null)
}

/// `getChannel()`.
fn get_channel(this: &Value, _: &[Value]) -> Outcome {
    this.get("channelContext")?.call("getChannel", &[])
}

/// `getCurrencyCode()`.
fn get_currency_code(this: &Value, _: &[Value]) -> Outcome {
    this.get("currencyContext")?.call("getCurrencyCode", &[])
}

/// `getLocaleCode()`.
fn get_locale_code(this: &Value, _: &[Value]) -> Outcome {
    this.get("localeContext")?.call("getLocaleCode", &[])
}

/// `getCustomer()`.
fn get_customer(this: &Value, _: &[Value]) -> Outcome {
    this.get("customerContext")?.call("getCustomer", &[])
}
