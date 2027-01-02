//! `GetCurrencyAction`.
//!
//! Upstream: payum/core/Payum/Core/Action/GetCurrencyAction.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Action\GetCurrencyAction";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Payum\Core\Action\ActionInterface"])
        .import(&[r"Payum\ISO4217\ISO4217"])
        .property("protected $iso4217")
        .property("private $usePayumIso4217 = false")
        .method("__construct(?ISO4217 $iso4217 = null)", constructor)
        .method("execute($request)", execute)
        .method("supports($request)", supports)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let iso4217 = &args[0];
    if iso4217.is_a(r"Payum\ISO4217\ISO4217") {
        php::trigger_error(&[
            &php::sprintf(&[
                &Value::from(
                    "Passing an instance of %s in %s is deprecated and won't be supported in \
                 version 2.",
                ),
                &Value::from(r"Payum\ISO4217\ISO4217"),
                &Value::from(r"Payum\Core\Action\GetCurrencyAction::__construct"),
            ])?,
            &Value::from(16384),
        ])?;
        this.set("usePayumIso4217", Value::from(true))?;
    }
    this.set(
        "iso4217",
        match iso4217.clone() {
            value if value.is_truthy() => value,
            _ => construct(r"Payum\ISO4217\ISO4217", &[])?,
        },
    )?;
    Ok(Value::Null)
}

/// `execute()`.
fn execute(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let mut currency = Value::Null;
    call_static(
        r"Payum\Core\Exception\RequestNotSupportedException",
        "assertSupports",
        &[this, request],
    )?;
    if this.get("usePayumIso4217")?.is_truthy() {
        currency = if php::is_numeric(&[&request.get("code")?])?.is_truthy() {
            this.get("iso4217")?
                .call("findByNumeric", &[&request.get("code")?])?
        } else {
            this.get("iso4217")?
                .call("findByAlpha3", &[&request.get("code")?])?
        };
    } else {
        currency = if php::is_numeric(&[&request.get("code")?])?.is_truthy() {
            call_static(
                r"Payum\Core\ISO4217\Currency",
                "createFromIso4217Numeric",
                &[&request.get("code")?],
            )?
        } else {
            call_static(
                r"Payum\Core\ISO4217\Currency",
                "createFromIso4217Alpha3",
                &[&request.get("code")?],
            )?
        };
    }
    request.set("alpha3", currency.call("getAlpha3", &[])?)?;
    request.set("country", currency.call("getCountry", &[])?)?;
    request.set("exp", currency.call("getExp", &[])?)?;
    request.set("name", currency.call("getName", &[])?)?;
    request.set("numeric", currency.call("getNumeric", &[])?)?;
    Ok(Value::Null)
}

/// `supports()`.
fn supports(_: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    Ok(Value::from(
        request.is_a(r"Payum\Core\Request\GetCurrency") && request.get("code")?.is_truthy(),
    ))
}
