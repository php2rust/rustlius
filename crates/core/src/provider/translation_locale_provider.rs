//! `TranslationLocaleProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Provider/TranslationLocaleProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Provider\TranslationLocaleProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\Translation\Provider\TranslationLocaleProviderInterface"])
        .import(&[r"Sylius\Component\Locale\Provider\LocaleCollectionProviderInterface"])
        .property("private LocaleCollectionProviderInterface $localeRepository")
        .property("private string $defaultLocaleCode")
        .method(
            "__construct(\
                 LocaleCollectionProviderInterface $localeRepository, string \
                 $defaultLocaleCode)",
            constructor,
        )
        .method("getDefinedLocalesCodes(): array", get_defined_locales_codes)
        .getter("getDefaultLocaleCode(): string", "defaultLocaleCode")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("localeRepository", args[0].clone())?;
    this.set("defaultLocaleCode", args[1].clone())?;
    Ok(Value::Null)
}

/// `getDefinedLocalesCodes()`.
fn get_defined_locales_codes(this: &Value, _: &[Value]) -> Outcome {
    let locales = this.get("localeRepository")?.call("getAll", &[])?;
    let mut locale_codes = php::array_map(&[
        &php::closure(move |args| {
            let locale = &args[0];
            php::strval(&locale.call("getCode", &[])?)
        }),
        &locales,
    ])?;
    let key = php::array_search(&[
        &this.get("defaultLocaleCode")?,
        &locale_codes,
        &Value::from(true),
    ])?;
    if same(&key, &Value::from(false)) || same(&key, &Value::from(0)) {
        return Ok(locale_codes);
    }
    php::unset(&mut locale_codes, &key)?;
    php::array_unshift(&mut locale_codes, &[&this.get("defaultLocaleCode")?])?;
    Ok(locale_codes)
}
