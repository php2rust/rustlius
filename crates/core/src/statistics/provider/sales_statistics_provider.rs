//! `SalesStatisticsProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Statistics/Provider/SalesStatisticsProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Statistics\Provider\SalesStatisticsProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Core\Statistics\Provider\SalesStatisticsProviderInterface",
        ])
        .import(&[
            "DatePeriod",
            "Generator",
            r"Sylius\Component\Core\Model\ChannelInterface",
            r"Sylius\Component\Core\Statistics\Registry\OrdersTotalsProviderRegistryInterface",
            r"Symfony\Contracts\Cache\CacheInterface",
        ])
        .property("private array $formatsMap = []")
        .property("private array $statisticsProviderRegistries = []")
        .property(
            "private readonly OrdersTotalsProviderRegistryInterface $ordersTotalsProviderRegistry",
        )
        .property("private readonly ?CacheInterface $cache")
        .property("private readonly int $cacheExpiresAfter")
        .method(
            "__construct(\
                 OrdersTotalsProviderRegistryInterface $ordersTotalsProviderRegistry, array \
                 $intervalsMap, iterable $statisticsProviderRegistries = [], ?CacheInterface \
                 $cache = null, int $cacheExpiresAfter = 1800)",
            constructor,
        )
        .method(
            "provide(\
                 string $intervalType, DatePeriod $datePeriod, ChannelInterface $channel): \
                 array",
            provide,
        )
        .method(
            "private getStatisticsData(\
                 string $intervalType, DatePeriod $datePeriod, ChannelInterface $channel, \
                 string $format): array",
            get_statistics_data,
        )
        .method(
            "private buildCacheKey(\
                 string $intervalType, DatePeriod $datePeriod, ChannelInterface $channel): \
                 string",
            build_cache_key,
        )
        .method(
            "private withFormattedDates(array $sales, string $format): array",
            with_formatted_dates,
        )
        .method(
            "private getPeriodFormat(string $intervalType): string",
            get_period_format,
        )
        .method(
            "private mergeArraysByPeriod(array $firstArray, array $secondArray): array",
            merge_arrays_by_period,
        )
        .method(
            "private generateMergedByPeriod(array $firstArray, array $secondArray): Generator",
            generate_merged_by_period,
        )
        .method(
            "private indexByPeriodWithKeys(array $items): array",
            index_by_period_with_keys,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("ordersTotalsProviderRegistry", args[0].clone())?;
    this.set("cache", args[3].clone())?;
    this.set("cacheExpiresAfter", args[4].clone())?;
    let intervals_map = &args[1];
    let statistics_provider_registries = &args[2];
    let cache = &args[3];
    for (type_, interval_map) in intervals_map.pairs()? {
        this.assign_item(
            "formatsMap",
            &[Some(type_.clone())],
            interval_map.item(&Value::from("period_format"))?,
        )?;
    }
    if cache.is_null() {
        php::trigger_deprecation(&[
            &Value::from("sylius/core"),
            &Value::from("2.1"),
            &Value::from(
                "Not passing $cache through constructor is deprecated and will be prohibited \
                 in Sylius 3.0.",
            ),
        ])?;
    }
    if same(
        statistics_provider_registries,
        &Value::from(PhpArray::new()),
    ) {
        php::trigger_deprecation(&[
            &Value::from("sylius/core"),
            &Value::from("2.1"),
            &Value::from(
                "Not passing $statisticsProviderRegistries through constructor is deprecated \
                 and will be prohibited in Sylius 3.0.",
            ),
        ])?;
        return Ok(Value::Null);
    }
    assert::all_is_instance_of(&[
        statistics_provider_registries,
        &Value::from(
            r"Sylius\Component\Core\Statistics\Registry\StatisticsProviderRegistryInterface",
        ),
        &php::sprintf(&[
            &Value::from(
                "All statistics provider registries should implement the \"%s\" interface.",
            ),
            &Value::from(
                r"Sylius\Component\Core\Statistics\Registry\StatisticsProviderRegistryInterface",
            ),
        ])?,
    ])?;
    this.set(
        "statisticsProviderRegistries",
        if statistics_provider_registries.is_a("Traversable") {
            php::iterator_to_array(&[statistics_provider_registries])?
        } else {
            statistics_provider_registries.clone()
        },
    )?;
    Ok(Value::Null)
}

/// `provide()`.
fn provide(this: &Value, args: &[Value]) -> Outcome {
    let interval_type = &args[0];
    let date_period = &args[1];
    let channel = &args[2];
    let format = this.call("getPeriodFormat", &[interval_type])?;
    if this.get("cache")?.is_null() {
        return this.call(
            "getStatisticsData",
            &[interval_type, date_period, channel, &format],
        );
    }
    this.get("cache")?.call(
        "get",
        &[
            &this.call("buildCacheKey", &[interval_type, date_period, channel])?,
            &{
                let this = this.clone();
                let interval_type = interval_type.clone();
                let date_period = date_period.clone();
                let channel = channel.clone();
                let format = format.clone();
                php::closure(move |args| {
                    let this = &this;
                    let item = &args[0];
                    item.call("expiresAfter", &[&this.get("cacheExpiresAfter")?])?;
                    this.call(
                        "getStatisticsData",
                        &[&interval_type, &date_period, &channel, &format],
                    )
                })
            },
        ],
    )
}

/// `getStatisticsData()`.
fn get_statistics_data(this: &Value, args: &[Value]) -> Outcome {
    let interval_type = &args[0];
    let date_period = &args[1];
    let channel = &args[2];
    let format = &args[3];
    if same(
        &this.get("statisticsProviderRegistries")?,
        &Value::from(PhpArray::new()),
    ) {
        let sales = this
            .get("ordersTotalsProviderRegistry")?
            .call("getByType", &[interval_type])?
            .call("provideForPeriodInChannel", &[date_period, channel])?;
        return this.call("withFormattedDates", &[&sales, format]);
    }
    let mut data = Value::from(PhpArray::new());
    for (_, statistics_provider_registry) in this.get("statisticsProviderRegistries")?.pairs()? {
        let result = statistics_provider_registry
            .call("getByType", &[interval_type])?
            .call("provideForPeriodInChannel", &[date_period, channel])?;
        data = if same(&data, &Value::from(PhpArray::new())) {
            result.clone()
        } else {
            this.call("mergeArraysByPeriod", &[&data, &result])?
        };
    }
    this.call("withFormattedDates", &[&data, format])
}

/// `buildCacheKey()`.
fn build_cache_key(_: &Value, args: &[Value]) -> Outcome {
    let interval_type = &args[0];
    let date_period = &args[1];
    let channel = &args[2];
    let start = date_period
        .call("getStartDate", &[])?
        .call("format", &[&Value::from("YmdH")])?;
    let end = match match date_period.call("getEndDate", &[])? {
        Value::Null => Value::Null,
        object => object.call("format", &[&Value::from("YmdH")])?,
    } {
        Value::Null => "null".into(),
        value => value,
    };
    php::sprintf(&[
        &Value::from("sylius_sales_statistics.%s.%s.%s.%s"),
        interval_type,
        &start,
        &end,
        &channel.call("getCode", &[])?,
    ])
}

/// `withFormattedDates()`.
fn with_formatted_dates(_: &Value, args: &[Value]) -> Outcome {
    let sales = &args[0];
    let format = &args[1];
    php::array_map(&[
        &{
            let format = format.clone();
            php::closure(move |args| {
                let entry = &args[0];
                php::array_merge(&[
                    &Value::from(
                        php_array!["period" => entry.item(&Value::from("period"))?.call("format", &[&format])?],
                    ),
                    &php::array_diff_key(&[entry, &Value::from(php_array!["period" => true])])?,
                ])
            })
        },
        sales,
    ])
}

/// `getPeriodFormat()`.
fn get_period_format(this: &Value, args: &[Value]) -> Outcome {
    let interval_type = &args[0];
    assert::key_exists(&[&this.get("formatsMap")?, interval_type])?;
    this.get("formatsMap")?.item(interval_type)
}

/// `mergeArraysByPeriod()`.
fn merge_arrays_by_period(this: &Value, args: &[Value]) -> Outcome {
    let first_array = &args[0];
    let second_array = &args[1];
    this.call("generateMergedByPeriod", &[first_array, second_array])
}

/// `generateMergedByPeriod()`: PHP gives the items one at a time.
fn generate_merged_by_period(this: &Value, args: &[Value]) -> Outcome {
    let first_array = &args[0];
    let second_array = &args[1];
    let list = this.call("indexByPeriodWithKeys", &[first_array])?;
    let indexed_first_array = list.item(&Value::from(0))?;
    let first_array_keys = list.item(&Value::from(1))?;
    let list = this.call("indexByPeriodWithKeys", &[second_array])?;
    let indexed_second_array = list.item(&Value::from(0))?;
    let second_array_keys = list.item(&Value::from(1))?;
    let all_keys = php::array_keys(&[&php::array_merge(&[
        &php::array_fill_keys(&[&first_array_keys, &Value::from(true)])?,
        &php::array_fill_keys(&[&second_array_keys, &Value::from(true)])?,
    ])?])?;
    let mut merged = Vec::new();
    for (_, key) in all_keys.pairs()? {
        let mut item_from_first_array = match indexed_first_array.item(&key)? {
            Value::Null => Value::from(PhpArray::new()),
            value => value,
        };
        let mut item_from_second_array = match indexed_second_array.item(&key)? {
            Value::Null => Value::from(PhpArray::new()),
            value => value,
        };
        let period = match item_from_first_array.item(&Value::from("period"))? {
            Value::Null => match item_from_second_array.item(&Value::from("period"))? {
                Value::Null => Value::Null,
                value => value,
            },
            value => value,
        };
        assert::is_instance_of(&[&period, &Value::from("DateTimeInterface")])?;
        php::unset(&mut item_from_first_array, &Value::from("period"))?;
        php::unset(&mut item_from_second_array, &Value::from("period"))?;
        merged.push(php::array_merge(&[
            &Value::from(php_array!["period" => period.clone()]),
            &item_from_first_array,
            &item_from_second_array,
        ])?);
    }
    Ok(PhpArray::list(merged).into())
}

/// `indexByPeriodWithKeys()`.
fn index_by_period_with_keys(_: &Value, args: &[Value]) -> Outcome {
    let items = &args[0];
    let mut result = Value::from(PhpArray::new());
    let mut keys = Value::from(PhpArray::new());
    for (_, item) in items.pairs()? {
        let period = match item.item(&Value::from("period"))? {
            Value::Null => Value::Null,
            value => value,
        };
        assert::is_instance_of(&[&period, &Value::from("DateTimeInterface")])?;
        let key = period.call("format", &[&Value::from("c")])?;
        php::assign(&mut result, &[Some(key.clone())], item.clone())?;
        php::assign(&mut keys, &[None], key.clone())?;
    }
    Ok(Value::from(php_array![result.clone(), keys.clone()]))
}
