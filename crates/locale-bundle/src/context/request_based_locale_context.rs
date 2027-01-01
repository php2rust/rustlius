//! `RequestBasedLocaleContext`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/LocaleBundle/Context/RequestBasedLocaleContext.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\LocaleBundle\Context\RequestBasedLocaleContext";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Locale\Context\LocaleContextInterface"])
        .import(&[
            r"Sylius\Component\Locale\Provider\LocaleProviderInterface",
            r"Symfony\Component\HttpFoundation\RequestStack",
        ])
        .property("private RequestStack $requestStack")
        .property("private LocaleProviderInterface $localeProvider")
        .method(
            "__construct(RequestStack $requestStack, LocaleProviderInterface $localeProvider)",
            constructor,
        )
        .method("getLocaleCode(): string", get_locale_code)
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
    let locale_code = request
        .get("attributes")?
        .call("get", &[&Value::from("_locale")])?;
    if locale_code.is_null() {
        return Err(php::exception(
            r"Sylius\Component\Locale\Context\LocaleNotFoundException",
            &[&Value::from(
                "No locale attribute is set on the master request.",
            )],
        )?);
    }
    let available_locales_codes = this
        .get("localeProvider")?
        .call("getAvailableLocalesCodes", &[])?;
    if !php::in_array(&[&locale_code, &available_locales_codes, &Value::from(true)])?.is_truthy() {
        return Err(php::to_thrown(&call_static(
            r"Sylius\Component\Locale\Context\LocaleNotFoundException",
            "notAvailable",
            &[&locale_code, &available_locales_codes],
        )?));
    }
    Ok(locale_code)
}
