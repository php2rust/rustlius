//! `LocaleNotFoundException`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Locale/Context/LocaleNotFoundException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Locale\Context\LocaleNotFoundException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("RuntimeException")
        .import(&["Exception"])
        .method(
            "__construct(?string $message = null, ?Exception $previousException = null)",
            constructor,
        )
        .method("static notFound(string $localeCode): self", not_found)
        .method(
            "static notAvailable(string $localeCode, array $availableLocalesCodes): self",
            not_available,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let message = &args[0];
    let previous_exception = &args[1];
    this.call_of(
        "RuntimeException",
        "__construct",
        &[
            &match message.clone() {
                value if value.is_truthy() => value,
                _ => "Locale could not be found!".into(),
            },
            &Value::from(0),
            previous_exception,
        ],
    )?;
    Ok(Value::Null)
}

/// `notFound()`.
fn not_found(_: &Value, args: &[Value]) -> Outcome {
    let locale_code = &args[0];
    construct(
        r"Sylius\Component\Locale\Context\LocaleNotFoundException",
        &[&php::sprintf(&[
            &Value::from("Locale \"%s\" cannot be found!"),
            locale_code,
        ])?],
    )
}

/// `notAvailable()`.
fn not_available(_: &Value, args: &[Value]) -> Outcome {
    let locale_code = &args[0];
    let available_locales_codes = &args[1];
    construct(
        r"Sylius\Component\Locale\Context\LocaleNotFoundException",
        &[&php::sprintf(&[
            &Value::from("Locale \"%s\" is not available! The available ones are: \"%s\"."),
            locale_code,
            &php::implode(&[&Value::from("\", \""), available_locales_codes])?,
        ])?],
    )
}
