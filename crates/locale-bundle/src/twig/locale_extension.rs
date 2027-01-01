//! `LocaleExtension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/LocaleBundle/Twig/LocaleExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\LocaleBundle\Twig\LocaleExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Twig\Extension\AbstractExtension")
        .import(&[
            r"Sylius\Component\Locale\Context\LocaleContextInterface",
            r"Sylius\Component\Locale\Converter\LocaleConverterInterface",
        ])
        .property("private LocaleConverterInterface $localeConverter")
        .property("private LocaleContextInterface $localeContext")
        .method(
            "__construct(\
                 LocaleConverterInterface $localeConverter, LocaleContextInterface \
                 $localeContext)",
            constructor,
        )
        .method("getFilters(): array", get_filters)
        .method(
            "convertCodeToName(string $code, ?string $localeCode = null): string",
            convert_code_to_name,
        )
        .method(
            "getLocaleCode(?string $localeCode): ?string",
            get_locale_code,
        )
        .method("getCountryCode(string $locale): ?string", get_country_code)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("localeConverter", args[0].clone())?;
    this.set("localeContext", args[1].clone())?;
    Ok(Value::Null)
}

/// `getFilters()`.
fn get_filters(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![
        construct(
            r"Twig\TwigFilter",
            &[
                &Value::from("sylius_locale_name"),
                &Value::from(php_array![this.clone(), "convertCodeToName"])
            ]
        )?,
        construct(
            r"Twig\TwigFilter",
            &[
                &Value::from("sylius_locale_country"),
                &Value::from(php_array![this.clone(), "getCountryCode"])
            ]
        )?
    ]))
}

/// `convertCodeToName()`.
fn convert_code_to_name(this: &Value, args: &[Value]) -> Outcome {
    let code = &args[0];
    let locale_code = &args[1];
    match php::attempt(|| {
        this.get("localeConverter")?.call(
            "convertCodeToName",
            &[code, &this.call("getLocaleCode", &[locale_code])?],
        )
    }) {
        Ok(value) => return Ok(value),
        Err(thrown) if php::is_thrown(&thrown, &["InvalidArgumentException"]) => {
            return Ok(code.clone());
        }
        Err(thrown) => return Err(thrown),
    }
}

/// `getLocaleCode()`.
fn get_locale_code(this: &Value, args: &[Value]) -> Outcome {
    let locale_code = &args[0];
    if !locale_code.is_null() {
        return Ok(locale_code.clone());
    }
    match php::attempt(|| this.get("localeContext")?.call("getLocaleCode", &[])) {
        Ok(value) => return Ok(value),
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[r"Sylius\Component\Locale\Context\LocaleNotFoundException"],
            ) =>
        {
            return Ok(Value::Null);
        }
        Err(thrown) => return Err(thrown),
    }
}

/// `getCountryCode()`.
fn get_country_code(_: &Value, args: &[Value]) -> Outcome {
    let locale = &args[0];
    call_static("Locale", "getRegion", &[locale])
}
