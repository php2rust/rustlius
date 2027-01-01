//! `ConvertMoneyExtension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/MoneyBundle/Twig/ConvertMoneyExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\MoneyBundle\Twig\ConvertMoneyExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Twig\Extension\AbstractExtension")
        .import(&[r"Sylius\Component\Currency\Converter\CurrencyConverterInterface"])
        .property("private CurrencyConverterInterface $currencyConverter")
        .method(
            "__construct(CurrencyConverterInterface $currencyConverter)",
            constructor,
        )
        .method("getFilters(): array", get_filters)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("currencyConverter", args[0].clone())?;
    Ok(Value::Null)
}

/// `getFilters()`.
fn get_filters(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![construct(
        r"Twig\TwigFilter",
        &[
            &Value::from("sylius_convert_money"),
            &Value::from(php_array![this.get("currencyConverter")?, "convert"])
        ]
    )?]))
}
