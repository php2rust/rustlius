//! `LocaleConverter`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Locale/Converter/LocaleConverter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Locale\Converter\LocaleConverter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Locale\Converter\LocaleConverterInterface"])
        .method(
            "convertNameToCode(string $name, ?string $locale = null): string",
            convert_name_to_code,
        )
        .method(
            "convertCodeToName(string $code, ?string $locale = null): string",
            convert_code_to_name,
        )
        .register();
}

/// `convertNameToCode()`.
fn convert_name_to_code(_: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let locale = &args[1];
    let names = call_static(
        r"Symfony\Component\Intl\Locales",
        "getNames",
        &[&match locale.clone() {
            Value::Null => "en".into(),
            value => value,
        }],
    )?;
    let code = php::array_search(&[name, &names, &Value::from(true)])?;
    assert::string(&[
        &code,
        &php::sprintf(&[
            &Value::from("Cannot find code for \"%s\" locale name"),
            name,
        ])?,
    ])?;
    Ok(code)
}

/// `convertCodeToName()`.
fn convert_code_to_name(_: &Value, args: &[Value]) -> Outcome {
    let code = &args[0];
    let locale = &args[1];
    match php::attempt(|| {
        intl::locale(&[
            code,
            &match locale.clone() {
                Value::Null => "en".into(),
                value => value,
            },
        ])
    }) {
        Ok(value) => return Ok(value),
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[r"Symfony\Component\Intl\Exception\MissingResourceException"],
            ) =>
        {
            let e = php::caught(thrown);
            return Err(php::exception(
                "InvalidArgumentException",
                &[
                    &php::sprintf(&[
                        &Value::from("Cannot find name for \"%s\" locale code"),
                        code,
                    ])?,
                    &Value::from(0),
                    &e,
                ],
            )?);
        }
        Err(thrown) => return Err(thrown),
    }
}
