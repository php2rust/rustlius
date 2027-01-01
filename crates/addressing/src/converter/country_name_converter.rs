//! `CountryNameConverter`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Addressing/Converter/CountryNameConverter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Addressing\Converter\CountryNameConverter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Addressing\Converter\CountryNameConverterInterface"])
        .method(
            "convertToCode(string $name, string $locale = 'en'): string",
            convert_to_code,
        )
        .register();
}

/// `convertToCode()`.
fn convert_to_code(_: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let locale = &args[1];
    let names = call_static(r"Symfony\Component\Intl\Countries", "getNames", &[locale])?;
    let country_code = php::array_search(&[name, &names, &Value::from(true)])?;
    if same(&Value::from(false), &country_code) {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from("Country \"%s\" not found! Available names: %s."),
                name,
                &php::implode(&[&Value::from(", "), &names])?,
            ])?],
        )?);
    }
    Ok(country_code)
}
