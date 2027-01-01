//! `CurrencyNotFoundException`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Currency/Context/CurrencyNotFoundException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Currency\Context\CurrencyNotFoundException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("RuntimeException")
        .import(&["Exception"])
        .method(
            "__construct(?string $message = null, ?Exception $previousException = null)",
            constructor,
        )
        .method("static notFound(string $currencyCode): self", not_found)
        .method("static disabled(string $currencyCode): self", disabled)
        .method(
            "static notAvailable(string $currencyCode, array $availableCurrenciesCodes): self",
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
                _ => "Currency could not be found!".into(),
            },
            &Value::from(0),
            previous_exception,
        ],
    )?;
    Ok(Value::Null)
}

/// `notFound()`.
fn not_found(_: &Value, args: &[Value]) -> Outcome {
    let currency_code = &args[0];
    construct(
        r"Sylius\Component\Currency\Context\CurrencyNotFoundException",
        &[&php::sprintf(&[
            &Value::from("Currency \"%s\" cannot be found!"),
            currency_code,
        ])?],
    )
}

/// `disabled()`.
fn disabled(_: &Value, args: &[Value]) -> Outcome {
    let currency_code = &args[0];
    construct(
        r"Sylius\Component\Currency\Context\CurrencyNotFoundException",
        &[&php::sprintf(&[
            &Value::from("Currency \"%s\" is disabled!"),
            currency_code,
        ])?],
    )
}

/// `notAvailable()`.
fn not_available(_: &Value, args: &[Value]) -> Outcome {
    let currency_code = &args[0];
    let available_currencies_codes = &args[1];
    construct(
        r"Sylius\Component\Currency\Context\CurrencyNotFoundException",
        &[&php::sprintf(&[
            &Value::from("Currency \"%s\" is not available! The available ones are: \"%s\"."),
            currency_code,
            &php::implode(&[&Value::from("\", \""), available_currencies_codes])?,
        ])?],
    )
}
