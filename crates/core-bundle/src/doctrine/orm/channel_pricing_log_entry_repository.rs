//! `ChannelPricingLogEntryRepository`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Doctrine/ORM/ChannelPricingLogEntryRepository.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Doctrine\ORM\ChannelPricingLogEntryRepository";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Doctrine\ORM\EntityRepository")
        .implements(&[
            r"Sylius\Component\Core\Repository\ChannelPricingLogEntryRepositoryInterface",
        ])
        .import(&[
            "DateTimeInterface",
            r"Doctrine\ORM\QueryBuilder",
            r"Sylius\Component\Core\Model\ChannelPricingInterface",
            r"Sylius\Component\Core\Model\ChannelPricingLogEntryInterface",
        ])
        .method(
            "createByChannelPricingIdListQueryBuilder(mixed $channelPricingId): QueryBuilder",
            create_by_channel_pricing_id_list_query_builder,
        )
        .method(
            "findOlderThan(DateTimeInterface $date, ?int $limit = null): array",
            find_older_than,
        )
        .method(
            "findLatestOneByChannelPricing(\
                 ChannelPricingInterface $channelPricing): ?ChannelPricingLogEntryInterface",
            find_latest_one_by_channel_pricing,
        )
        .method(
            "findLowestPriceInPeriod(\
                 int $latestChannelPricingLogEntryId, ChannelPricingInterface $channelPricing, \
                 DateTimeInterface $startDate): ?int",
            find_lowest_price_in_period,
        )
        .method(
            "private findLowestPriceSetInPeriod(\
                 int $latestChannelPricingLogEntryId, ChannelPricingInterface $channelPricing, \
                 DateTimeInterface $startDate): ?int",
            find_lowest_price_set_in_period,
        )
        .method(
            "private findLatestPriceSetBeyondPeriod(\
                 ChannelPricingInterface $channelPricing, DateTimeInterface $startDate): ?int",
            find_latest_price_set_beyond_period,
        )
        .register();
}

/// `createByChannelPricingIdListQueryBuilder()`.
fn create_by_channel_pricing_id_list_query_builder(this: &Value, args: &[Value]) -> Outcome {
    let channel_pricing_id = &args[0];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call(
            "innerJoin",
            &[
                &Value::from("o.channelPricing"),
                &Value::from("channelPricing"),
            ],
        )?
        .call(
            "andWhere",
            &[&Value::from("channelPricing = :channelPricingId")],
        )?
        .call("orderBy", &[&Value::from("o.id"), &Value::from("DESC")])?
        .call(
            "setParameter",
            &[&Value::from("channelPricingId"), channel_pricing_id],
        )
}

/// `findOlderThan()`.
fn find_older_than(this: &Value, args: &[Value]) -> Outcome {
    let date = &args[0];
    let limit = &args[1];
    let query_builder = this
        .call("createQueryBuilder", &[&Value::from("o")])?
        .call("andWhere", &[&Value::from("o.loggedAt < :date")])?
        .call("setParameter", &[&Value::from("date"), date])?;
    if !limit.is_null() {
        assert::positive_integer(&[limit])?;
        query_builder.call("setMaxResults", &[limit])?;
    }
    query_builder.call("getQuery", &[])?.call("getResult", &[])
}

/// `findLatestOneByChannelPricing()`.
fn find_latest_one_by_channel_pricing(this: &Value, args: &[Value]) -> Outcome {
    let channel_pricing = &args[0];
    let channel_pricing_log_entry = this
        .call("createQueryBuilder", &[&Value::from("o")])?
        .call(
            "andWhere",
            &[&Value::from("o.channelPricing = :channelPricing")],
        )?
        .call(
            "setParameter",
            &[&Value::from("channelPricing"), channel_pricing],
        )?
        .call("orderBy", &[&Value::from("o.id"), &Value::from("DESC")])?
        .call("setMaxResults", &[&Value::from(1)])?
        .call("getQuery", &[])?
        .call("getOneOrNullResult", &[])?;
    Ok(channel_pricing_log_entry)
}

/// `findLowestPriceInPeriod()`.
fn find_lowest_price_in_period(this: &Value, args: &[Value]) -> Outcome {
    let latest_channel_pricing_log_entry_id = &args[0];
    let channel_pricing = &args[1];
    let start_date = &args[2];
    let lowest_price_set_in_period = this.call(
        "findLowestPriceSetInPeriod",
        &[
            latest_channel_pricing_log_entry_id,
            channel_pricing,
            start_date,
        ],
    )?;
    let latest_price_set_beyond_period = this.call(
        "findLatestPriceSetBeyondPeriod",
        &[channel_pricing, start_date],
    )?;
    if lowest_price_set_in_period.is_null() {
        return Ok(latest_price_set_beyond_period);
    }
    if latest_price_set_beyond_period.is_null() {
        return Ok(lowest_price_set_in_period);
    }
    if ops::less(&latest_price_set_beyond_period, &lowest_price_set_in_period) {
        return Ok(latest_price_set_beyond_period);
    }
    Ok(lowest_price_set_in_period)
}

/// `findLowestPriceSetInPeriod()`.
fn find_lowest_price_set_in_period(this: &Value, args: &[Value]) -> Outcome {
    let latest_channel_pricing_log_entry_id = &args[0];
    let channel_pricing = &args[1];
    let start_date = &args[2];
    let channel_pricing_log_entry = this
        .call("createQueryBuilder", &[&Value::from("o")])?
        .call("andWhere", &[&Value::from("o.loggedAt >= :startDate")])?
        .call(
            "andWhere",
            &[&Value::from("o.id != :channelPricingLogEntryId")],
        )?
        .call(
            "andWhere",
            &[&Value::from("o.channelPricing = :channelPricing")],
        )?
        .call("setParameter", &[&Value::from("startDate"), start_date])?
        .call(
            "setParameter",
            &[&Value::from("channelPricing"), channel_pricing],
        )?
        .call(
            "setParameter",
            &[
                &Value::from("channelPricingLogEntryId"),
                latest_channel_pricing_log_entry_id,
            ],
        )?
        .call("orderBy", &[&Value::from("o.price"), &Value::from("ASC")])?
        .call("setMaxResults", &[&Value::from(1)])?
        .call("getQuery", &[])?
        .call("getOneOrNullResult", &[])?;
    Ok(match channel_pricing_log_entry.clone() {
        Value::Null => Value::Null,
        object => object.call("getPrice", &[])?,
    })
}

/// `findLatestPriceSetBeyondPeriod()`.
fn find_latest_price_set_beyond_period(this: &Value, args: &[Value]) -> Outcome {
    let channel_pricing = &args[0];
    let start_date = &args[1];
    let channel_pricing_log_entry = this
        .call("createQueryBuilder", &[&Value::from("o")])?
        .call("andWhere", &[&Value::from("o.loggedAt < :startDate")])?
        .call(
            "andWhere",
            &[&Value::from("o.channelPricing = :channelPricing")],
        )?
        .call("setParameter", &[&Value::from("startDate"), start_date])?
        .call(
            "setParameter",
            &[&Value::from("channelPricing"), channel_pricing],
        )?
        .call("orderBy", &[&Value::from("o.id"), &Value::from("DESC")])?
        .call("setMaxResults", &[&Value::from(1)])?
        .call("getQuery", &[])?
        .call("getOneOrNullResult", &[])?;
    Ok(match channel_pricing_log_entry.clone() {
        Value::Null => Value::Null,
        object => object.call("getPrice", &[])?,
    })
}
