//! `ExchangeRate`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Currency/Model/ExchangeRate.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Currency\Model\ExchangeRate";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Currency\Model\ExchangeRateInterface",
            r"Sylius\Resource\Model\ResourceInterface",
        ])
        .uses(resource::model::timestampable::timestampable)
        .property("protected $id")
        .property("protected $ratio")
        .property("protected $sourceCurrency")
        .property("protected $targetCurrency")
        .method("__construct()", constructor)
        .getter("getId()", "id")
        .method("getRatio(): ?float", get_ratio)
        .setter("setRatio(?float $ratio): void", "ratio")
        .getter("getSourceCurrency(): ?CurrencyInterface", "sourceCurrency")
        .setter(
            "setSourceCurrency(CurrencyInterface $currency): void",
            "sourceCurrency",
        )
        .getter("getTargetCurrency(): ?CurrencyInterface", "targetCurrency")
        .setter(
            "setTargetCurrency(CurrencyInterface $currency): void",
            "targetCurrency",
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.set("createdAt", construct("DateTime", &[])?)?;
    Ok(Value::Null)
}

/// `getRatio()`.
fn get_ratio(this: &Value, _: &[Value]) -> Outcome {
    let ratio = this.get("ratio")?;
    Ok(if php::is_string(&[&ratio])?.is_truthy() {
        php::floatval(&ratio)
    } else {
        ratio
    })
}
