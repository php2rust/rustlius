//! `ExchangeRateRepository`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CurrencyBundle/Doctrine/ORM/ExchangeRateRepository.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CurrencyBundle\Doctrine\ORM\ExchangeRateRepository";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Doctrine\ORM\EntityRepository")
        .implements(&[r"Sylius\Component\Currency\Repository\ExchangeRateRepositoryInterface"])
        .import(&[r"Sylius\Component\Currency\Model\ExchangeRateInterface"])
        .method(
            "findOneWithCurrencyPair(\
                 string $firstCurrencyCode, string $secondCurrencyCode): \
                 ?ExchangeRateInterface",
            find_one_with_currency_pair,
        )
        .register();
}

/// `findOneWithCurrencyPair()`.
fn find_one_with_currency_pair(this: &Value, args: &[Value]) -> Outcome {
    let first_currency_code = &args[0];
    let second_currency_code = &args[1];
    let expr = this
        .call("getEntityManager", &[])?
        .call("getExpressionBuilder", &[])?;
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("addSelect", &[&Value::from("sourceCurrency")])?
        .call("addSelect", &[&Value::from("targetCurrency")])?
        .call(
            "innerJoin",
            &[
                &Value::from("o.sourceCurrency"),
                &Value::from("sourceCurrency"),
            ],
        )?
        .call(
            "innerJoin",
            &[
                &Value::from("o.targetCurrency"),
                &Value::from("targetCurrency"),
            ],
        )?
        .call(
            "andWhere",
            &[&expr.call(
                "orX",
                &[
                    &Value::from(
                        "sourceCurrency.code = :firstCurrency AND targetCurrency.code = \
                 :secondCurrency",
                    ),
                    &Value::from(
                        "targetCurrency.code = :firstCurrency AND sourceCurrency.code = \
                 :secondCurrency",
                    ),
                ],
            )?],
        )?
        .call(
            "setParameter",
            &[&Value::from("firstCurrency"), first_currency_code],
        )?
        .call(
            "setParameter",
            &[&Value::from("secondCurrency"), second_currency_code],
        )?
        .call("getQuery", &[])?
        .call("getOneOrNullResult", &[])
}
