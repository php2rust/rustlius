//! `CurrencySwitcherComponent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Twig/Component/Common/CurrencySwitcherComponent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\Twig\Component\Common\CurrencySwitcherComponent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .uses(twig_hooks_bundle::twig::component::hookable_component::hookable_component)
        .import(&[
            r"Sylius\Component\Channel\Context\ChannelContextInterface",
            r"Sylius\Component\Currency\Context\CurrencyContextInterface",
        ])
        .property("protected ChannelContextInterface $channelContext")
        .property("protected CurrencyContextInterface $currencyContext")
        .method(
            "__construct(\
                 ChannelContextInterface $channelContext, CurrencyContextInterface \
                 $currencyContext)",
            constructor,
        )
        .method("activeCurrency(): string", active_currency)
        .method("availableCurrencies(): array", available_currencies)
        .attribute("", "AsTwigComponent", &[])
        .attribute(
            "activeCurrency",
            "ExposeInTemplate",
            &[("0", "active_currency".into())],
        )
        .attribute(
            "availableCurrencies",
            "ExposeInTemplate",
            &[("0", "available_currencies".into())],
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("channelContext", args[0].clone())?;
    this.set("currencyContext", args[1].clone())?;
    Ok(Value::Null)
}

/// `activeCurrency()`.
fn active_currency(this: &Value, _: &[Value]) -> Outcome {
    this.get("currencyContext")?.call("getCurrencyCode", &[])
}

/// `availableCurrencies()`.
fn available_currencies(this: &Value, _: &[Value]) -> Outcome {
    let channel = this.get("channelContext")?.call("getChannel", &[])?;
    php::array_map(&[
        &php::closure(move |args| {
            let currency = &args[0];
            currency.call("getCode", &[])
        }),
        &channel.call("getCurrencies", &[])?.call("toArray", &[])?,
    ])
}
