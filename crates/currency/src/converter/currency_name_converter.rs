//! `CurrencyNameConverter`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Currency/Converter/CurrencyNameConverter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Currency\Converter\CurrencyNameConverter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Currency\Converter\CurrencyNameConverterInterface"])
        .method(
            "convertToCode(string $name, ?string $locale = null): string",
            convert_to_code,
        )
        .register();
}

/// `convertToCode()`.
fn convert_to_code(_: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let locale = &args[1];
    let names = call_static(
        r"Symfony\Component\Intl\Currencies",
        "getNames",
        &[&match locale.clone() {
            Value::Null => "en".into(),
            value => value,
        }],
    )?;
    let currency_code = php::array_search(&[name, &names, &Value::from(true)])?;
    if same(&Value::from(false), &currency_code) {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from("Currency \"%s\" not found! Available names: %s."),
                name,
                &php::implode(&[&Value::from(", "), &names])?,
            ])?],
        )?);
    }
    Ok(currency_code)
}
