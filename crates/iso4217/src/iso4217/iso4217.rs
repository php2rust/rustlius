//! `ISO4217`.
//!
//! Upstream: alcohol/iso4217/ISO4217.php

use std::sync::LazyLock;

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Alcohol\ISO4217";

/// `$currencies`.
static CURRENCIES: LazyLock<Value> = LazyLock::new(|| {
    let text = Value::from(include_str!("../../data/currencies.json"));
    php::json_decode(&[&text, &Value::from(true)]).unwrap_or_default()
});

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&["Countable", "IteratorAggregate", "Traversable"])
        .import(&["Generator"])
        .method("getByCode(string $code): array", get_by_code)
        .method("getByAlpha3(string $alpha3): array", get_by_alpha3)
        .method("getByNumeric(string $numeric): array", get_by_numeric)
        .method("getByCountry(string $alpha2): array", get_by_country)
        .method("getAll(): array", |_, _| Ok(CURRENCIES.clone()))
        .method("count(): int", count)
        .method("getIterator(): Generator", get_iterator)
        .register();
}

/// `getByCode()`.
fn get_by_code(_: &Value, args: &[Value]) -> Outcome {
    let code = &args[0];
    for (_, currency) in CURRENCIES.pairs()? {
        if same(
            &Value::from(0),
            &php::strcasecmp(&[code, &currency.item(&Value::from("alpha3"))?])?,
        ) || same(
            &Value::from(0),
            &php::strcasecmp(&[code, &currency.item(&Value::from("numeric"))?])?,
        ) {
            return Ok(currency);
        }
    }
    Err(php::exception(
        r"Alcohol\ISO4217\Exception\OutOfBoundsException",
        &[&php::concat(&[
            &Value::from("ISO 4217 does not contain: "),
            code,
        ])?],
    )?)
}

/// `getByAlpha3()`.
fn get_by_alpha3(this: &Value, args: &[Value]) -> Outcome {
    let alpha3 = &args[0];
    if same(
        &Value::from(0),
        &php::preg_match(&[&Value::from(r"/^[a-zA-Z]{3}\z/"), alpha3])?,
    ) {
        return Err(php::exception(
            r"Alcohol\ISO4217\Exception\DomainException",
            &[&php::concat(&[
                &Value::from("Not a valid alpha3: "),
                alpha3,
            ])?],
        )?);
    }
    this.call("getByCode", &[alpha3])
}

/// `getByNumeric()`.
fn get_by_numeric(this: &Value, args: &[Value]) -> Outcome {
    let numeric = &args[0];
    if same(
        &Value::from(0),
        &php::preg_match(&[&Value::from(r"/^[0-9]{3}\z/"), numeric])?,
    ) {
        return Err(php::exception(
            r"Alcohol\ISO4217\Exception\DomainException",
            &[&php::concat(&[
                &Value::from("Not a valid numeric: "),
                numeric,
            ])?],
        )?);
    }
    this.call("getByCode", &[numeric])
}

/// `getByCountry()`.
fn get_by_country(_: &Value, args: &[Value]) -> Outcome {
    let alpha2 = &args[0];
    if same(
        &Value::from(0),
        &php::preg_match(&[&Value::from(r"/^[a-zA-Z]{2}\z/"), alpha2])?,
    ) {
        return Err(php::exception(
            r"Alcohol\ISO4217\Exception\DomainException",
            &[&php::concat(&[
                &Value::from("Not a valid alpha2: "),
                alpha2,
            ])?],
        )?);
    }
    let needle = php::strtoupper(&[alpha2])?;
    let mut matches = Value::from(PhpArray::new());
    for (_, currency) in CURRENCIES.pairs()? {
        if php::in_array(&[
            &needle,
            &php::to_array(&currency.item(&Value::from("country"))?)?,
            &Value::from(true),
        ])?
        .is_truthy()
        {
            php::assign(&mut matches, &[None], currency.clone())?;
        }
    }
    if same(&Value::from(PhpArray::new()), &matches) {
        return Err(php::exception(
            r"Alcohol\ISO4217\Exception\OutOfBoundsException",
            &[&php::concat(&[
                &Value::from("ISO 4217 does not contain a currency for: "),
                alpha2,
            ])?],
        )?);
    }
    Ok(matches)
}

/// `count()`.
fn count(_: &Value, _: &[Value]) -> Outcome {
    php::count(&[&CURRENCIES])
}

/// `getIterator()`.
fn get_iterator(_: &Value, _: &[Value]) -> Outcome {
    let mut yielded = Value::from(PhpArray::new());
    for (_, currency) in CURRENCIES.pairs()? {
        php::assign(&mut yielded, &[None], currency.clone())?;
    }
    construct("ArrayIterator", &[&yielded])
}
