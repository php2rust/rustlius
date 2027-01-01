//! `ChannelBasedLocaleProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Provider/ChannelBasedLocaleProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Provider\ChannelBasedLocaleProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Locale\Provider\LocaleProviderInterface"])
        .import(&[r"Sylius\Component\Channel\Context\ChannelContextInterface"])
        .property("private ChannelContextInterface $channelContext")
        .property("private string $defaultLocaleCode")
        .method(
            "__construct(ChannelContextInterface $channelContext, string $defaultLocaleCode)",
            constructor,
        )
        .method(
            "getAvailableLocalesCodes(): array",
            get_available_locales_codes,
        )
        .method("getDefaultLocaleCode(): string", get_default_locale_code)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("channelContext", args[0].clone())?;
    this.set("defaultLocaleCode", args[1].clone())?;
    Ok(Value::Null)
}

/// `getAvailableLocalesCodes()`.
fn get_available_locales_codes(this: &Value, _: &[Value]) -> Outcome {
    match php::attempt(|| {
        let channel = this.get("channelContext")?.call("getChannel", &[])?;
        channel
            .call("getLocales", &[])?
            .call(
                "map",
                &[&php::closure(move |args| {
                    let locale = &args[0];
                    php::strval(&locale.call("getCode", &[])?)
                })],
            )?
            .call("toArray", &[])
    }) {
        Ok(value) => Ok(value),
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[r"Sylius\Component\Channel\Context\ChannelNotFoundException"],
            ) =>
        {
            Ok(Value::from(php_array![this.get("defaultLocaleCode")?]))
        }
        Err(thrown) => Err(thrown),
    }
}

/// `getDefaultLocaleCode()`.
fn get_default_locale_code(this: &Value, _: &[Value]) -> Outcome {
    match php::attempt(|| {
        let channel = this.get("channelContext")?.call("getChannel", &[])?;
        channel.call("getDefaultLocale", &[])?.call("getCode", &[])
    }) {
        Ok(value) => Ok(value),
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[r"Sylius\Component\Channel\Context\ChannelNotFoundException"],
            ) =>
        {
            this.get("defaultLocaleCode")
        }
        Err(thrown) => Err(thrown),
    }
}
