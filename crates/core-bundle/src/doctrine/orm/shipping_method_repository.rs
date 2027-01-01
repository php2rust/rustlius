//! `ShippingMethodRepository`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Doctrine/ORM/ShippingMethodRepository.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Doctrine\ORM\ShippingMethodRepository";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ShippingBundle\Doctrine\ORM\ShippingMethodRepository")
        .implements(&[r"Sylius\Component\Core\Repository\ShippingMethodRepositoryInterface"])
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
        .method(
            "findEnabledForZonesAndChannel(array $zones, ChannelInterface $channel): array",
            find_enabled_for_zones_and_channel,
        )
        .method(
            "findByChannelCodeInConfiguration(string $channelCode): array",
            find_by_channel_code_in_configuration,
        )
        .method(
            "protected createEnabledForChannelQueryBuilder(\
                 ChannelInterface $channel): QueryBuilder",
            create_enabled_for_channel_query_builder,
        )
        .register();
}

/// `createListQueryBuilder()`.
fn create_list_query_builder(this: &Value, args: &[Value]) -> Outcome {
    let locale = &args[0];
    this.call("createQueryBuilder", &[&Value::from("o")])?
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
    this.call("createEnabledForChannelQueryBuilder", &[channel])?
        .call("getQuery", &[])?
        .call("getResult", &[])
}

/// `findEnabledForZonesAndChannel()`.
fn find_enabled_for_zones_and_channel(this: &Value, args: &[Value]) -> Outcome {
    let zones = &args[0];
    let channel = &args[1];
    this.call("createEnabledForChannelQueryBuilder", &[channel])?
        .call("andWhere", &[&Value::from("o.zone IN (:zones)")])?
        .call("setParameter", &[&Value::from("zones"), zones])?
        .call("getQuery", &[])?
        .call("getResult", &[])
}

/// `findByChannelCodeInConfiguration()`.
fn find_by_channel_code_in_configuration(this: &Value, args: &[Value]) -> Outcome {
    let channel_code = &args[0];
    let shipping_methods = this.call("findAll", &[])?;
    php::array_filter(&[&shipping_methods, &{
        let channel_code = channel_code.clone();
        php::closure(move |args| {
            let method = &args[0];
            let configuration = method.call("getConfiguration", &[])?;
            php::array_key_exists(&[&channel_code, &configuration])
        })
    }])
}

/// `createEnabledForChannelQueryBuilder()`.
fn create_enabled_for_channel_query_builder(this: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("andWhere", &[&Value::from("o.enabled = :enabled")])?
        .call("andWhere", &[&Value::from("o.archivedAt IS NULL")])?
        .call("andWhere", &[&Value::from(":channel MEMBER OF o.channels")])?
        .call("setParameter", &[&Value::from("channel"), channel])?
        .call(
            "setParameter",
            &[&Value::from("enabled"), &Value::from(true)],
        )?
        .call(
            "addOrderBy",
            &[&Value::from("o.position"), &Value::from("ASC")],
        )
}
