//! `CurrencyStorage`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Currency/CurrencyStorage.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Currency\CurrencyStorage";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Core\Currency\CurrencyStorageInterface"])
        .import(&[
            r"Sylius\Component\Core\Model\ChannelInterface",
            r"Sylius\Resource\Storage\StorageInterface",
        ])
        .property("private StorageInterface $storage")
        .method("__construct(StorageInterface $storage)", constructor)
        .method(
            "set(ChannelInterface $channel, string $currencyCode): void",
            set,
        )
        .method("get(ChannelInterface $channel): ?string", get)
        .method(
            "private provideKey(ChannelInterface $channel): string",
            provide_key,
        )
        .method(
            "private isBaseCurrency(string $currencyCode, ChannelInterface $channel): bool",
            is_base_currency,
        )
        .method(
            "private isAvailableCurrency(string $currencyCode, ChannelInterface $channel): bool",
            is_available_currency,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("storage", args[0].clone())?;
    Ok(Value::Null)
}

/// `set()`.
fn set(this: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    let currency_code = &args[1];
    if this
        .call("isBaseCurrency", &[currency_code, channel])?
        .is_truthy()
        || !this
            .call("isAvailableCurrency", &[currency_code, channel])?
            .is_truthy()
    {
        this.get("storage")?
            .call("remove", &[&this.call("provideKey", &[channel])?])?;
        return Ok(Value::Null);
    }
    this.get("storage")?.call(
        "set",
        &[&this.call("provideKey", &[channel])?, currency_code],
    )?;
    Ok(Value::Null)
}

/// `get()`.
fn get(this: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    this.get("storage")?
        .call("get", &[&this.call("provideKey", &[channel])?])
}

/// `provideKey()`.
fn provide_key(_: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    php::concat(&[&Value::from("_currency_"), &channel.call("getCode", &[])?])
}

/// `isBaseCurrency()`.
fn is_base_currency(_: &Value, args: &[Value]) -> Outcome {
    let currency_code = &args[0];
    let channel = &args[1];
    Ok(Value::from(same(
        currency_code,
        &channel.call("getBaseCurrency", &[])?.call("getCode", &[])?,
    )))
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
