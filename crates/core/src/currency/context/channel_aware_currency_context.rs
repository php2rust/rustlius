//! `ChannelAwareCurrencyContext`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Currency/Context/ChannelAwareCurrencyContext.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Currency\Context\ChannelAwareCurrencyContext";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Currency\Context\CurrencyContextInterface"])
        .import(&[
            r"Sylius\Component\Channel\Context\ChannelContextInterface",
            r"Sylius\Component\Core\Model\ChannelInterface",
            r"Sylius\Component\Currency\Context\CurrencyContextInterface",
        ])
        .property("private CurrencyContextInterface $currencyContext")
        .property("private ChannelContextInterface $channelContext")
        .method(
            "__construct(\
                 CurrencyContextInterface $currencyContext, ChannelContextInterface \
                 $channelContext)",
            constructor,
        )
        .method("getCurrencyCode(): string", get_currency_code)
        .method(
            "private isAvailableCurrency(string $currencyCode, ChannelInterface $channel): bool",
            is_available_currency,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("currencyContext", args[0].clone())?;
    this.set("channelContext", args[1].clone())?;
    Ok(Value::Null)
}

/// `getCurrencyCode()`.
fn get_currency_code(this: &Value, _: &[Value]) -> Outcome {
    let channel = this.get("channelContext")?.call("getChannel", &[])?;
    match php::attempt(|| {
        let currency_code = this.get("currencyContext")?.call("getCurrencyCode", &[])?;
        if !this
            .call("isAvailableCurrency", &[&currency_code, &channel])?
            .is_truthy()
        {
            return channel.call("getBaseCurrency", &[])?.call("getCode", &[]);
        }
        Ok(currency_code)
    }) {
        Ok(value) => return Ok(value),
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[r"Sylius\Component\Currency\Context\CurrencyNotFoundException"],
            ) =>
        {
            return channel.call("getBaseCurrency", &[])?.call("getCode", &[]);
        }
        Err(thrown) => return Err(thrown),
    }
}

/// `isAvailableCurrency()`.
fn is_available_currency(_: &Value, args: &[Value]) -> Outcome {
    let currency_code = &args[0];
    let channel = &args[1];
    let available_currencies = php::array_map(&[
        &php::closure(move |args| {
            let currency = &args[0];
            currency.call("getCode", &[])
        }),
        &channel.call("getCurrencies", &[])?.call("toArray", &[])?,
    ])?;
    php::in_array(&[currency_code, &available_currencies, &Value::from(true)])
}
