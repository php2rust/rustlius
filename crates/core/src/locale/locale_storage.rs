//! `LocaleStorage`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Locale/LocaleStorage.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Locale\LocaleStorage";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Core\Locale\LocaleStorageInterface"])
        .import(&[
            r"Sylius\Component\Channel\Model\ChannelInterface",
            r"Sylius\Resource\Storage\StorageInterface",
        ])
        .property("private StorageInterface $storage")
        .method("__construct(StorageInterface $storage)", constructor)
        .method(
            "set(ChannelInterface $channel, string $localeCode): void",
            set,
        )
        .method("get(ChannelInterface $channel): string", get)
        .method(
            "private provideKey(ChannelInterface $channel): string",
            provide_key,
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
    let locale_code = &args[1];
    this.get("storage")?
        .call("set", &[&this.call("provideKey", &[channel])?, locale_code])?;
    Ok(Value::Null)
}

/// `get()`.
fn get(this: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    let locale_code = this
        .get("storage")?
        .call("get", &[&this.call("provideKey", &[channel])?])?;
    if locale_code.is_null() {
        return Err(php::exception(
            r"Sylius\Component\Locale\Context\LocaleNotFoundException",
            &[&Value::from("No locale is set for current channel!")],
        )?);
    }
    Ok(locale_code)
}

/// `provideKey()`.
fn provide_key(_: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    php::concat(&[&Value::from("_locale_"), &channel.call("getCode", &[])?])
}
