//! `CurrencyConverter`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Currency/Converter/CurrencyConverter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Currency\Converter\CurrencyConverter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Currency\Converter\CurrencyConverterInterface"])
        .import(&[
            r"Sylius\Component\Currency\Model\ExchangeRateInterface",
            r"Sylius\Component\Currency\Repository\ExchangeRateRepositoryInterface",
        ])
        .property("private ?array $cache = null")
        .property("private ExchangeRateRepositoryInterface $exchangeRateRepository")
        .method(
            "__construct(ExchangeRateRepositoryInterface $exchangeRateRepository)",
            constructor,
        )
        .method(
            "convert(int $value, string $sourceCurrencyCode, string $targetCurrencyCode): int",
            convert,
        )
        .method(
            "private findExchangeRate(\
                 string $sourceCode, string $targetCode): ?ExchangeRateInterface",
            find_exchange_rate,
        )
        .method(
            "private createIndex(string $prefix, string $suffix): string",
            create_index,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("exchangeRateRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `convert()`.
fn convert(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let source_currency_code = &args[1];
    let target_currency_code = &args[2];
    if same(source_currency_code, target_currency_code) {
        return Ok(value.clone());
    }
    let exchange_rate = this.call(
        "findExchangeRate",
        &[source_currency_code, target_currency_code],
    )?;
    if exchange_rate.is_null() {
        return Ok(value.clone());
    }
    if same(
        &exchange_rate
            .call("getSourceCurrency", &[])?
            .call("getCode", &[])?,
        source_currency_code,
    ) {
        return Ok(php::intval(&php::round(&[&ops::mul(
            value,
            &exchange_rate.call("getRatio", &[])?,
        )?])?));
    }
    Ok(php::intval(&php::round(&[&ops::div(
        value,
        &exchange_rate.call("getRatio", &[])?,
    )?])?))
}

/// `findExchangeRate()`.
fn find_exchange_rate(this: &Value, args: &[Value]) -> Outcome {
    let source_code = &args[0];
    let target_code = &args[1];
    let source_target_index = this.call("createIndex", &[source_code, target_code])?;
    if this.get("cache")?.has_item(&source_target_index)? {
        return this.get("cache")?.item(&source_target_index);
    }
    let target_source_index = this.call("createIndex", &[target_code, source_code])?;
    if this.get("cache")?.has_item(&target_source_index)? {
        return this.get("cache")?.item(&target_source_index);
    }
    Ok({
        this.assign_item(
            "cache",
            &[Some(source_target_index.clone())],
            this.get("exchangeRateRepository")?
                .call("findOneWithCurrencyPair", &[source_code, target_code])?,
        )?;
        this.get("cache")?.item(&source_target_index)?
    })
}

/// `createIndex()`.
fn create_index(_: &Value, args: &[Value]) -> Outcome {
    let prefix = &args[0];
    let suffix = &args[1];
    php::sprintf(&[&Value::from("%s-%s"), prefix, suffix])
}
