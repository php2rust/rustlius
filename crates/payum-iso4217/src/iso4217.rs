//! `ISO4217`.
//!
//! Upstream: payum/iso4217/ISO4217.php

use std::sync::LazyLock;

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\ISO4217\ISO4217";

/// `static::$rawCurrencies`.
static RAW_CURRENCIES: LazyLock<Value> = LazyLock::new(|| {
    let text = Value::from(include_str!("../data/currencies.json"));
    php::json_decode(&[&text, &Value::from(true)]).unwrap_or_default()
});

fn currencies() -> Outcome<Vec<Value>> {
    Ok(RAW_CURRENCIES
        .pairs()?
        .into_iter()
        .map(|(_, currency)| currency)
        .collect())
}

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("protected $currencies = []")
        .method("findByCode($code)", find_by_code)
        .method("findByAlpha3($alpha3)", find_by_alpha3)
        .method("findByNumeric($numeric)", find_by_numeric)
        .method("findAll()", find_all)
        .method("protected create(array $currency)", create)
        .register();
}

/// `findByCode()`.
fn find_by_code(this: &Value, args: &[Value]) -> Outcome {
    let code = &args[0];
    for currency in currencies()? {
        if php::strcasecmp(&[code, &currency.item(&Value::from("alpha3"))?])?.int() == 0 {
            return this.call("create", &[&currency]);
        }
    }
    Err(php::exception(
        "RuntimeException",
        &[&php::concat(&[
            &Value::from("ISO 4217 does not contain: "),
            code,
        ])?],
    )?)
}

/// `findByAlpha3()`.
fn find_by_alpha3(this: &Value, args: &[Value]) -> Outcome {
    let alpha3 = &args[0];
    if !php::preg_match(&[&Value::from("/^[a-zA-Z]{3}$/"), alpha3])?.is_truthy() {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&php::concat(&[
                &Value::from("Not a valid alpha3: "),
                alpha3,
            ])?],
        )?);
    }
    this.call("findByCode", &[alpha3])
}

/// `findByNumeric()`.
fn find_by_numeric(this: &Value, args: &[Value]) -> Outcome {
    let numeric = &args[0];
    if !php::preg_match(&[&Value::from("/^[0-9]{3}$/"), numeric])?.is_truthy() {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&php::concat(&[
                &Value::from("Not a valid numeric: "),
                numeric,
            ])?],
        )?);
    }
    for currency in currencies()? {
        if php::strcasecmp(&[numeric, &currency.item(&Value::from("numeric"))?])?.int() == 0 {
            return this.call("create", &[&currency]);
        }
    }
    Err(php::exception(
        "RuntimeException",
        &[&php::concat(&[
            &Value::from("ISO 4217 does not contain: "),
            numeric,
        ])?],
    )?)
}

/// `findAll()`.
fn find_all(this: &Value, _: &[Value]) -> Outcome {
    let all = currencies()?
        .iter()
        .map(|currency| this.call("create", &[currency]))
        .collect::<Outcome<Vec<_>>>()?;
    Ok(PhpArray::list(all).into())
}

/// `create()`.
fn create(this: &Value, args: &[Value]) -> Outcome {
    let currency = &args[0];
    if loose(
        &Value::from(false),
        &Value::from(
            this.get("currencies")?
                .has_item(&currency.item(&Value::from("alpha3"))?)?,
        ),
    ) {
        this.assign_item(
            "currencies",
            &[Some(currency.item(&Value::from("alpha3"))?)],
            construct(
                r"Payum\ISO4217\Currency",
                &[
                    &currency.item(&Value::from("name"))?,
                    &currency.item(&Value::from("alpha3"))?,
                    &currency.item(&Value::from("numeric"))?,
                    &currency.item(&Value::from("exp"))?,
                    &currency.item(&Value::from("country"))?,
                ],
            )?,
        )?;
    }
    this.get("currencies")?
        .item(&currency.item(&Value::from("alpha3"))?)
}
