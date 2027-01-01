//! `LocaleProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Locale/Provider/LocaleProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Locale\Provider\LocaleProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Locale\Provider\LocaleProviderInterface"])
        .property("private LocaleCollectionProviderInterface $localeRepository")
        .property("private string $defaultLocaleCode")
        .method(
            "__construct(\
                 LocaleCollectionProviderInterface $localeRepository, string \
                 $defaultLocaleCode)",
            constructor,
        )
        .method(
            "getAvailableLocalesCodes(): array",
            get_available_locales_codes,
        )
        .getter("getDefaultLocaleCode(): string", "defaultLocaleCode")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("localeRepository", args[0].clone())?;
    this.set("defaultLocaleCode", args[1].clone())?;
    Ok(Value::Null)
}

/// `getAvailableLocalesCodes()`.
fn get_available_locales_codes(this: &Value, _: &[Value]) -> Outcome {
    let locales = this.get("localeRepository")?.call("getAll", &[])?;
    php::array_map(&[
        &php::closure(move |args| {
            let locale = &args[0];
            php::strval(&locale.call("getCode", &[])?)
        }),
        &locales,
    ])
}
