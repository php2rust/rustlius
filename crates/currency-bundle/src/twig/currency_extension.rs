//! `CurrencyExtension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CurrencyBundle/Twig/CurrencyExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CurrencyBundle\Twig\CurrencyExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Twig\Extension\AbstractExtension")
        .method("getFilters(): array", get_filters)
        .method(
            "convertCurrencyCodeToSymbol(string $code): string",
            convert_currency_code_to_symbol,
        )
        .register();
}

/// `getFilters()`.
fn get_filters(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![construct(
        r"Twig\TwigFilter",
        &[
            &Value::from("sylius_currency_symbol"),
            &Value::from(php_array![this.clone(), "convertCurrencyCodeToSymbol"])
        ]
    )?]))
}

/// `convertCurrencyCodeToSymbol()`.
fn convert_currency_code_to_symbol(_: &Value, args: &[Value]) -> Outcome {
    let code = &args[0];
    call_static(r"Symfony\Component\Intl\Currencies", "getSymbol", &[code])
}
