//! `StorageBasedLocaleContext`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Locale/Context/StorageBasedLocaleContext.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Locale\Context\StorageBasedLocaleContext";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Locale\Context\LocaleContextInterface"])
        .import(&[
            r"Sylius\Component\Channel\Context\ChannelContextInterface",
            r"Sylius\Component\Core\Locale\LocaleStorageInterface",
            r"Sylius\Component\Locale\Provider\LocaleProviderInterface",
        ])
        .property("private ChannelContextInterface $channelContext")
        .property("private LocaleStorageInterface $localeStorage")
        .property("private LocaleProviderInterface $localeProvider")
        .method(
            "__construct(\
                 ChannelContextInterface $channelContext, LocaleStorageInterface \
                 $localeStorage, LocaleProviderInterface $localeProvider)",
            constructor,
        )
        .method("getLocaleCode(): string", get_locale_code)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("channelContext", args[0].clone())?;
    this.set("localeStorage", args[1].clone())?;
    this.set("localeProvider", args[2].clone())?;
    Ok(Value::Null)
}

/// `getLocaleCode()`.
fn get_locale_code(this: &Value, _: &[Value]) -> Outcome {
    let mut locale_code = Value::Null;
    let available_locales_codes = this
        .get("localeProvider")?
        .call("getAvailableLocalesCodes", &[])?;
    match php::attempt(|| {
        locale_code = this.get("localeStorage")?.call(
            "get",
            &[&this.get("channelContext")?.call("getChannel", &[])?],
        )?;
        Ok(())
    }) {
        Ok(()) => {}
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[
                    r"Sylius\Component\Channel\Context\ChannelNotFoundException",
                    r"Sylius\Resource\Exception\StorageUnavailableException",
                ],
            ) =>
        {
            let exception = php::caught(thrown);
            return Err(php::exception(
                r"Sylius\Component\Locale\Context\LocaleNotFoundException",
                &[&Value::Null, &exception],
            )?);
        }
        Err(thrown) => return Err(thrown),
    }
    if !php::in_array(&[&locale_code, &available_locales_codes, &Value::from(true)])?.is_truthy() {
        return Err(php::to_thrown(&call_static(
            r"Sylius\Component\Locale\Context\LocaleNotFoundException",
            "notAvailable",
            &[&locale_code, &available_locales_codes],
        )?));
    }
    Ok(locale_code)
}
