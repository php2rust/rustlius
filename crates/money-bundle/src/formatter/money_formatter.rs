//! `MoneyFormatter`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/MoneyBundle/Formatter/MoneyFormatter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\MoneyBundle\Formatter\MoneyFormatter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\MoneyBundle\Formatter\MoneyFormatterInterface"])
        .method(
            "format(int $amount, string $currencyCode, ?string $locale = null): string",
            format,
        )
        .register();
}

/// `format()`.
fn format(_: &Value, args: &[Value]) -> Outcome {
    let amount = &args[0];
    let currency_code = &args[1];
    let locale = &args[2];
    let formatter = construct(
        "NumberFormatter",
        &[
            &match locale.clone() {
                Value::Null => "en".into(),
                value => value,
            },
            &Value::from(2),
        ],
    )?;
    let result = formatter.call(
        "formatCurrency",
        &[
            &php::abs(&[&ops::div(amount, &Value::from(100))?])?,
            currency_code,
        ],
    )?;
    assert::not_same(&[
        &Value::from(false),
        &result,
        &php::sprintf(&[
            &Value::from("The amount \"%s\" of type %s cannot be formatted to currency \"%s\"."),
            amount,
            &php::gettype(&[amount])?,
            currency_code,
        ])?,
    ])?;
    Ok(if !ops::less(amount, &Value::from(0)) {
        result.clone()
    } else {
        php::concat(&[&Value::from("-"), &result])?
    })
}
