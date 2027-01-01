//! `GetStatisticsHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/QueryHandler/GetStatisticsHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\QueryHandler\GetStatisticsHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Bundle\ApiBundle\Query\GetStatistics",
            r"Sylius\Component\Channel\Repository\ChannelRepositoryInterface",
            r"Sylius\Component\Core\Statistics\Provider\StatisticsProviderInterface",
            r"Sylius\Component\Core\Statistics\ValueObject\Statistics",
        ])
        .property("private StatisticsProviderInterface $statisticsProvider")
        .property("private ChannelRepositoryInterface $channelRepository")
        .method(
            "__construct(\
                 StatisticsProviderInterface $statisticsProvider, ChannelRepositoryInterface \
                 $channelRepository)",
            constructor,
        )
        .method("__invoke(GetStatistics $query): Statistics", invoke)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("statisticsProvider", args[0].clone())?;
    this.set("channelRepository", args[1].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let query = &args[0];
    let channel = this
        .get("channelRepository")?
        .call("findOneByCode", &[&query.call("getChannelCode", &[])?])?;
    if channel.is_null() {
        return Err(php::exception(
            r"Sylius\Bundle\ApiBundle\Exception\ChannelNotFoundException",
            &[&php::sprintf(&[
                &Value::from("Channel with code \"%s\" does not exist."),
                &query.call("getChannelCode", &[])?,
            ])?],
        )?);
    }
    this.get("statisticsProvider")?.call(
        "provide",
        &[
            &query.call("getIntervalType", &[])?,
            &query.call("getDatePeriod", &[])?,
            &channel,
        ],
    )
}
