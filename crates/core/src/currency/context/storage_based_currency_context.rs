//! `StorageBasedCurrencyContext`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Currency/Context/StorageBasedCurrencyContext.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Currency\Context\StorageBasedCurrencyContext";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Currency\Context\CurrencyContextInterface"])
        .import(&[
            r"Sylius\Component\Channel\Context\ChannelContextInterface",
            r"Sylius\Component\Core\Currency\CurrencyStorageInterface",
        ])
        .property("private ChannelContextInterface $channelContext")
        .property("private CurrencyStorageInterface $currencyStorage")
        .method(
            "__construct(\
                 ChannelContextInterface $channelContext, CurrencyStorageInterface \
                 $currencyStorage)",
            constructor,
        )
        .method("getCurrencyCode(): string", get_currency_code)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("channelContext", args[0].clone())?;
    this.set("currencyStorage", args[1].clone())?;
    Ok(Value::Null)
}

/// `getCurrencyCode()`.
fn get_currency_code(this: &Value, _: &[Value]) -> Outcome {
    let channel = this.get("channelContext")?.call("getChannel", &[])?;
    let currency_code = this.get("currencyStorage")?.call("get", &[&channel])?;
    if currency_code.is_null() {
        return Err(php::exception(
            r"Sylius\Component\Currency\Context\CurrencyNotFoundException",
            &[],
        )?);
    }
    Ok(currency_code)
}
