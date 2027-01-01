//! `ProviderBasedLocaleContext`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Locale/Context/ProviderBasedLocaleContext.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Locale\Context\ProviderBasedLocaleContext";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Locale\Context\LocaleContextInterface"])
        .import(&[r"Sylius\Component\Locale\Provider\LocaleProviderInterface"])
        .property("private LocaleProviderInterface $localeProvider")
        .method(
            "__construct(LocaleProviderInterface $localeProvider)",
            constructor,
        )
        .method("getLocaleCode(): string", get_locale_code)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("localeProvider", args[0].clone())?;
    Ok(Value::Null)
}

/// `getLocaleCode()`.
fn get_locale_code(this: &Value, _: &[Value]) -> Outcome {
    let available_locales_codes = this
        .get("localeProvider")?
        .call("getAvailableLocalesCodes", &[])?;
    let locale_code = this
        .get("localeProvider")?
        .call("getDefaultLocaleCode", &[])?;
    if !php::in_array(&[&locale_code, &available_locales_codes, &Value::from(true)])?.is_truthy() {
        return Err(php::to_thrown(&call_static(
            r"Sylius\Component\Locale\Context\LocaleNotFoundException",
            "notAvailable",
            &[&locale_code, &available_locales_codes],
        )?));
    }
    Ok(locale_code)
}
