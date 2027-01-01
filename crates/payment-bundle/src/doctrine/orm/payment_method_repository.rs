//! `PaymentMethodRepository`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Doctrine/ORM/PaymentMethodRepository.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PaymentBundle\Doctrine\ORM\PaymentMethodRepository";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Doctrine\ORM\EntityRepository")
        .implements(&[r"Sylius\Component\Payment\Repository\PaymentMethodRepositoryInterface"])
        .method(
            "findByName(string $name, string $locale): array",
            find_by_name,
        )
        .method(
            "countByGatewayFactoryName(string $factoryName): int",
            count_by_gateway_factory_name,
        )
        .method(
            "createPaginator(array $criteria = [], array $sorting = []): iterable",
            create_paginator,
        )
        .register();
}

/// `findByName()`.
fn find_by_name(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let locale = &args[1];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call(
            "innerJoin",
            &[&Value::from("o.translations"), &Value::from("translation")],
        )?
        .call("andWhere", &[&Value::from("translation.name = :name")])?
        .call("andWhere", &[&Value::from("translation.locale = :locale")])?
        .call("setParameter", &[&Value::from("name"), name])?
        .call("setParameter", &[&Value::from("locale"), locale])?
        .call("getQuery", &[])?
        .call("getResult", &[])
}

/// `countByGatewayFactoryName()`.
fn count_by_gateway_factory_name(this: &Value, args: &[Value]) -> Outcome {
    let factory_name = &args[0];
    Ok(php::intval(
        &this
            .call("createQueryBuilder", &[&Value::from("o")])?
            .call("select", &[&Value::from("COUNT(o.id)")])?
            .call(
                "innerJoin",
                &[
                    &Value::from("o.gatewayConfig"),
                    &Value::from("gatewayConfig"),
                ],
            )?
            .call(
                "andWhere",
                &[&Value::from("gatewayConfig.factoryName = :factoryName")],
            )?
            .call("setParameter", &[&Value::from("factoryName"), factory_name])?
            .call("getQuery", &[])?
            .call("getSingleScalarResult", &[])?,
    ))
}

/// `createPaginator()`.
fn create_paginator(this: &Value, args: &[Value]) -> Outcome {
    let criteria = &args[0];
    let sorting = &args[1];
    let query_builder = this
        .call("createQueryBuilder", &[&Value::from("o")])?
        .call(
            "leftJoin",
            &[&Value::from("o.translations"), &Value::from("translation")],
        )?;
    this.call("applyCriteria", &[&query_builder, criteria])?;
    this.call("applySorting", &[&query_builder, sorting])?;
    this.call("getPaginator", &[&query_builder])
}
