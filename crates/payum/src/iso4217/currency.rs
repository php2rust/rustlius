//! `Currency`.
//!
//! Upstream: payum/core/Payum/Core/ISO4217/Currency.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\ISO4217\Currency";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("private $name")
        .property("private $alpha3")
        .property("private $numeric")
        .property("private $exp")
        .property("private $country")
        .method(
            "__construct(string $name, string $alpha3, string $numeric, int $exp, $country)",
            constructor,
        )
        .getter("getName(): string", "name")
        .getter("getAlpha3(): string", "alpha3")
        .getter("getNumeric(): string", "numeric")
        .getter("getExp(): int", "exp")
        .getter("getCountry()", "country")
        .method(
            "static createFromIso4217Numeric(string $numeric): self",
            create_from_iso4217_numeric,
        )
        .method(
            "static createFromIso4217Alpha3(string $alpha3): self",
            create_from_iso4217_alpha3,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let alpha3 = &args[1];
    let numeric = &args[2];
    let exp = &args[3];
    let country = &args[4];
    this.set("name", name.clone())?;
    this.set("alpha3", alpha3.clone())?;
    this.set("numeric", numeric.clone())?;
    this.set("exp", exp.clone())?;
    this.set("country", country.clone())?;
    Ok(Value::Null)
}

/// `createFromIso4217Numeric()`.
fn create_from_iso4217_numeric(_: &Value, args: &[Value]) -> Outcome {
    let numeric = &args[0];
    let currency = construct(r"Alcohol\ISO4217", &[])?.call("getByNumeric", &[numeric])?;
    construct(
        r"Payum\Core\ISO4217\Currency",
        &[
            &currency.item(&Value::from("name"))?,
            &currency.item(&Value::from("alpha3"))?,
            &currency.item(&Value::from("numeric"))?,
            &currency.item(&Value::from("exp"))?,
            &currency.item(&Value::from("country"))?,
        ],
    )
}

/// `createFromIso4217Alpha3()`.
fn create_from_iso4217_alpha3(_: &Value, args: &[Value]) -> Outcome {
    let alpha3 = &args[0];
    let currency = construct(r"Alcohol\ISO4217", &[])?.call("getByAlpha3", &[alpha3])?;
    construct(
        r"Payum\Core\ISO4217\Currency",
        &[
            &currency.item(&Value::from("name"))?,
            &currency.item(&Value::from("alpha3"))?,
            &currency.item(&Value::from("numeric"))?,
            &currency.item(&Value::from("exp"))?,
            &currency.item(&Value::from("country"))?,
        ],
    )
}
