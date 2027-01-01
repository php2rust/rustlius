//! `CompositeCurrencyContext`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Currency/Context/CompositeCurrencyContext.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Currency\Context\CompositeCurrencyContext";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Currency\Context\CurrencyContextInterface"])
        .import(&[r"Laminas\Stdlib\PriorityQueue"])
        .property("private PriorityQueue $currencyContexts")
        .method("__construct()", constructor)
        .method(
            "addContext(CurrencyContextInterface $currencyContext, int $priority = 0): void",
            add_context,
        )
        .method("getCurrencyCode(): string", get_currency_code)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.set(
        "currencyContexts",
        construct(r"Laminas\Stdlib\PriorityQueue", &[])?,
    )?;
    Ok(Value::Null)
}

/// `addContext()`.
fn add_context(this: &Value, args: &[Value]) -> Outcome {
    let currency_context = &args[0];
    let priority = &args[1];
    this.get("currencyContexts")?
        .call("insert", &[currency_context, priority])?;
    Ok(Value::Null)
}

/// `getCurrencyCode()`.
fn get_currency_code(this: &Value, _: &[Value]) -> Outcome {
    let mut last_exception = Value::Null;
    for (_, currency_context) in this.get("currencyContexts")?.pairs()? {
        match php::attempt(|| currency_context.call("getCurrencyCode", &[])) {
            Ok(value) => return Ok(value),
            Err(thrown)
                if php::is_thrown(
                    &thrown,
                    &[r"Sylius\Component\Currency\Context\CurrencyNotFoundException"],
                ) =>
            {
                let exception = php::caught(thrown);
                last_exception = exception.clone();
                continue;
            }
            Err(thrown) => return Err(thrown),
        }
    }
    Err(php::exception(
        r"Sylius\Component\Currency\Context\CurrencyNotFoundException",
        &[&Value::Null, &last_exception],
    )?)
}
