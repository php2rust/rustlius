//! `PaymentMethodRepository`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Doctrine/ORM/PaymentMethodRepository.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Doctrine\ORM\PaymentMethodRepository";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\PaymentBundle\Doctrine\ORM\PaymentMethodRepository")
        .implements(&[r"Sylius\Component\Core\Repository\PaymentMethodRepositoryInterface"])
        .import(&[
            r"Doctrine\ORM\QueryBuilder",
            r"Sylius\Component\Core\Model\ChannelInterface",
        ])
        .method(
            "createListQueryBuilder(string $locale): QueryBuilder",
            create_list_query_builder,
        )
        .method(
            "findEnabledForChannel(ChannelInterface $channel): array",
            find_enabled_for_channel,
        )
        .register();
}

/// `createListQueryBuilder()`.
fn create_list_query_builder(this: &Value, args: &[Value]) -> Outcome {
    let locale = &args[0];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("addSelect", &[&Value::from("translation")])?
        .call(
            "leftJoin",
            &[
                &Value::from("o.gatewayConfig"),
                &Value::from("gatewayConfig"),
            ],
        )?
        .call(
            "leftJoin",
            &[
                &Value::from("o.translations"),
                &Value::from("translation"),
                &Value::from("WITH"),
                &Value::from("translation.locale = :locale"),
            ],
        )?
        .call("setParameter", &[&Value::from("locale"), locale])
}

/// `findEnabledForChannel()`.
fn find_enabled_for_channel(this: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("andWhere", &[&Value::from("o.enabled = :enabled")])?
        .call("andWhere", &[&Value::from(":channel MEMBER OF o.channels")])?
        .call("setParameter", &[&Value::from("channel"), channel])?
        .call(
            "setParameter",
            &[&Value::from("enabled"), &Value::from(true)],
        )?
        .call("addOrderBy", &[&Value::from("o.position")])?
        .call("getQuery", &[])?
        .call("getResult", &[])
}
