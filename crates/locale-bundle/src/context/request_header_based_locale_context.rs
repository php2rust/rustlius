//! `RequestHeaderBasedLocaleContext`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/LocaleBundle/Context/RequestHeaderBasedLocaleContext.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\LocaleBundle\Context\RequestHeaderBasedLocaleContext";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Locale\Context\LocaleContextInterface",
            r"Symfony\Contracts\Service\ResetInterface",
        ])
        .import(&[
            r"Sylius\Component\Locale\Provider\LocaleProviderInterface",
            r"Symfony\Component\HttpFoundation\RequestStack",
        ])
        .property("private array $availableLocalesCodes = []")
        .property("private RequestStack $requestStack")
        .property("private LocaleProviderInterface $localeProvider")
        .method(
            "__construct(RequestStack $requestStack, LocaleProviderInterface $localeProvider)",
            constructor,
        )
        .method("getLocaleCode(): string", get_locale_code)
        .method("reset(): void", reset)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("requestStack", args[0].clone())?;
    this.set("localeProvider", args[1].clone())?;
    Ok(Value::Null)
}

/// `getLocaleCode()`.
fn get_locale_code(this: &Value, _: &[Value]) -> Outcome {
    let request = this.get("requestStack")?.call("getMainRequest", &[])?;
    if request.is_null() {
        return Err(php::exception(
            r"Sylius\Component\Locale\Context\LocaleNotFoundException",
            &[&Value::from("No main request available.")],
        )?);
    }
    if same(
        &Value::from(PhpArray::new()),
        &this.get("availableLocalesCodes")?,
    ) {
        this.set(
            "availableLocalesCodes",
            php::array_unique(&[&php::array_merge(&[
                &Value::from(php_array![
                    this.get("localeProvider")?
                        .call("getDefaultLocaleCode", &[])?
                ]),
                &this
                    .get("localeProvider")?
                    .call("getAvailableLocalesCodes", &[])?,
            ])?])?,
        )?;
    }
    let prepended_available_locales_codes = php::array_merge(&[
        &Value::from(php_array!["no_Code"]),
        &this.get("availableLocalesCodes")?,
    ])?;
    let best_locale_code = request.call(
        "getPreferredLanguage",
        &[&prepended_available_locales_codes],
    )?;
    if !same(&Value::from("no_Code"), &best_locale_code)
        && php::in_array(&[
            &best_locale_code,
            &this.get("availableLocalesCodes")?,
            &Value::from(true),
        ])?
        .is_truthy()
    {
        return Ok(best_locale_code);
    }
    for (_, language) in request.call("getLanguages", &[])?.pairs()? {
        let locales_matching_language_prefix = php::array_values(&[&php::array_filter(&[
            &this.get("availableLocalesCodes")?,
            &{
                let language = language;
                php::closure(move |args| {
                    let code = &args[0];
                    php::str_starts_with(&[code, &php::concat(&[&language, &Value::from("_")])?])
                })
            },
        ])?])?;
        if !same(
            &Value::from(PhpArray::new()),
            &locales_matching_language_prefix,
        ) {
            return locales_matching_language_prefix.item(&Value::from(0));
        }
    }
    Err(php::exception(
        r"Sylius\Component\Locale\Context\LocaleNotFoundException",
        &[&php::sprintf(&[
            &Value::from("None of the available locales is acceptable: \"%s\"."),
            &php::implode(&[&Value::from("\", \""), &this.get("availableLocalesCodes")?])?,
        ])?],
    )?)
}

/// `reset()`.
fn reset(this: &Value, _: &[Value]) -> Outcome {
    this.set("availableLocalesCodes", Value::from(PhpArray::new()))?;
    Ok(Value::Null)
}
