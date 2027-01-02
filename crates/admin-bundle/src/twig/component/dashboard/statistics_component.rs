//! `StatisticsComponent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/Component/Dashboard/StatisticsComponent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Twig\Component\Dashboard\StatisticsComponent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .uses(ux_components::component_tools::component_tools)
        .uses(ux_components::default_action::default_action)
        .uses(twig_hooks_bundle::live_component::hookable_live_component::hookable_live_component)
        .uses(ui_bundle::twig::component::template_prop::template_prop)
        .import(&[
            "DateInterval",
            "DateTime",
            r"Sylius\Component\Channel\Repository\ChannelRepositoryInterface",
            r"Sylius\Component\Core\Statistics\Provider\StatisticsProviderInterface",
            r"Symfony\Component\Clock\ClockInterface",
        ])
        .property("string $channelCode")
        .property("string $startDate = 'first day of next month last year'")
        .property("string $endDate = 'first day of next month this year'")
        .property("string $period = 'year'")
        .property("string $interval = 'month'")
        .property("protected readonly ChannelRepositoryInterface $channelRepository")
        .property("protected readonly StatisticsProviderInterface $statisticsProvider")
        .property("protected readonly ?ClockInterface $clock")
        .method(
            "__construct(\
                 ChannelRepositoryInterface $channelRepository, StatisticsProviderInterface \
                 $statisticsProvider, ?ClockInterface $clock = null)",
            constructor,
        )
        .method("getStatistics(): array", get_statistics)
        .method(
            "changeRange(string $period, string $interval): void",
            change_range,
        )
        .setter("changeChannel(string $channelCode): void", "channelCode")
        .method("getPreviousPeriod(): void", get_previous_period)
        .method("getNextPeriod(): void", get_next_period)
        .method("private resolveInterval(): DateInterval", resolve_interval)
        .method("private resolveDates(): void", resolve_dates)
        .method(
            "private resolveChangePeriodInterval(): string",
            resolve_change_period_interval,
        )
        .method(
            "private createDateTime(string $datetime): DateTime",
            create_date_time,
        )
        .attribute("", "AsLiveComponent", &[])
        .attribute("$channelCode", "LiveProp", &[])
        .attribute("$startDate", "LiveProp", &[])
        .attribute("$endDate", "LiveProp", &[])
        .attribute("$period", "LiveProp", &[])
        .attribute("$interval", "LiveProp", &[])
        .attribute(
            "getStatistics",
            "ExposeInTemplate",
            &[("name", "statistics".into())],
        )
        .attribute("changeRange", "LiveAction", &[])
        .attribute("changeRange($period)", "LiveArg", &[])
        .attribute("changeRange($interval)", "LiveArg", &[])
        .attribute(
            "changeChannel",
            "LiveListener",
            &[("0", "sylius:admin:channel_changed".into())],
        )
        .attribute("changeChannel($channelCode)", "LiveArg", &[])
        .attribute("getPreviousPeriod", "LiveAction", &[])
        .attribute("getNextPeriod", "LiveAction", &[])
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("channelRepository", args[0].clone())?;
    this.set("statisticsProvider", args[1].clone())?;
    this.set("clock", args[2].clone())?;
    if this.get("clock")?.is_null() {
        php::trigger_deprecation(&[
            &Value::from("sylius/admin-bundle"),
            &Value::from("2.1.9"),
            &Value::from(
                "Not passing $clock through constructor is deprecated and will be prohibited \
                 in Sylius 3.0.",
            ),
        ])?;
    }
    Ok(Value::Null)
}

/// `getStatistics()`.
fn get_statistics(this: &Value, _: &[Value]) -> Outcome {
    let channel = this
        .get("channelRepository")?
        .call("findOneByCode", &[&this.get("channelCode")?])?;
    let statistics = this.get("statisticsProvider")?.call(
        "provide",
        &[
            &this.get("interval")?,
            &construct(
                "DatePeriod",
                &[
                    &this.call("createDateTime", &[&this.get("startDate")?])?,
                    &this.call("resolveInterval", &[])?,
                    &this.call("createDateTime", &[&this.get("endDate")?])?,
                ],
            )?,
            &channel,
        ],
    )?;
    let sale_list = statistics.call("getSales", &[])?;
    let sales_summary = Value::from(
        php_array!["intervals" => php::array_column(&[&sale_list, &Value::from("period")])?, "sales" => php::array_map(&[&php::closure(move |args| { let total = &args[0];
php::number_format(&[&php::abs(&[&ops::div(total, &Value::from(100))?])?, &Value::from(2), &Value::from("."), &Value::from("")])
 }), &php::array_column(&[&sale_list, &Value::from("total")])?])?, "paid_orders_count" => php::array_column(&[&sale_list, &Value::from("paidOrdersCount")])?],
    );
    Ok(Value::from(
        php_array!["business_activity_summary" => statistics.call("getBusinessActivitySummary", &[])?, "channel" => channel.clone(), "currency_symbol" => call_static(r"Symfony\Component\Intl\Currencies", "getSymbol", &[&channel.call("getBaseCurrency", &[])?.call("getCode", &[])?])?, "sales_summary" => sales_summary.clone()],
    ))
}

/// `changeRange()`.
fn change_range(this: &Value, args: &[Value]) -> Outcome {
    let period = &args[0];
    let interval = &args[1];
    this.set("period", period.clone())?;
    this.set("interval", interval.clone())?;
    this.call("resolveDates", &[])?;
    Ok(Value::Null)
}

/// `getPreviousPeriod()`.
fn get_previous_period(this: &Value, _: &[Value]) -> Outcome {
    this.set(
        "startDate",
        this.call("createDateTime", &[&this.get("startDate")?])?
            .call(
                "sub",
                &[&construct(
                    "DateInterval",
                    &[&this.call("resolveChangePeriodInterval", &[])?],
                )?],
            )?
            .call("format", &[&Value::from("Y-m-d")])?,
    )?;
    this.set(
        "endDate",
        this.call("createDateTime", &[&this.get("endDate")?])?
            .call(
                "sub",
                &[&construct(
                    "DateInterval",
                    &[&this.call("resolveChangePeriodInterval", &[])?],
                )?],
            )?
            .call("format", &[&Value::from("Y-m-d")])?,
    )?;
    Ok(Value::Null)
}

/// `getNextPeriod()`.
fn get_next_period(this: &Value, _: &[Value]) -> Outcome {
    this.set(
        "startDate",
        this.call("createDateTime", &[&this.get("startDate")?])?
            .call(
                "add",
                &[&construct(
                    "DateInterval",
                    &[&this.call("resolveChangePeriodInterval", &[])?],
                )?],
            )?
            .call("format", &[&Value::from("Y-m-d")])?,
    )?;
    this.set(
        "endDate",
        this.call("createDateTime", &[&this.get("endDate")?])?
            .call(
                "add",
                &[&construct(
                    "DateInterval",
                    &[&this.call("resolveChangePeriodInterval", &[])?],
                )?],
            )?
            .call("format", &[&Value::from("Y-m-d")])?,
    )?;
    Ok(Value::Null)
}

/// `resolveInterval()`.
fn resolve_interval(this: &Value, _: &[Value]) -> Outcome {
    let interval = {
        let subject = this.get("interval")?;
        if same(&subject, &Value::from("day")) {
            "P1D".into()
        } else if same(&subject, &Value::from("month")) {
            "P1M".into()
        } else {
            return Err(php::exception(
                "InvalidArgumentException",
                &[&php::sprintf(&[
                    &Value::from("Interval \"%s\" is not supported."),
                    &this.get("interval")?,
                ])?],
            )?);
        }
    };
    construct("DateInterval", &[&interval])
}

/// `resolveDates()`.
fn resolve_dates(this: &Value, _: &[Value]) -> Outcome {
    let list = {
        let subject = this.get("period")?;
        if same(&subject, &Value::from("year")) {
            Value::from(php_array![
                this.call(
                    "createDateTime",
                    &[&Value::from("first day of next month last year")]
                )?
                .call("format", &[&Value::from("Y-m-d")])?,
                this.call(
                    "createDateTime",
                    &[&Value::from("first day of next month this year")]
                )?
                .call("format", &[&Value::from("Y-m-d")])?
            ])
        } else if same(&subject, &Value::from("month")) {
            Value::from(php_array![
                this.call("createDateTime", &[&Value::from("+1 day -1 month")])?
                    .call("format", &[&Value::from("Y-m-d")])?,
                this.call("createDateTime", &[&Value::from("+1 day")])?
                    .call("format", &[&Value::from("Y-m-d")])?
            ])
        } else if same(&subject, &Value::from("2 weeks")) {
            Value::from(php_array![
                this.call("createDateTime", &[&Value::from("+1 day -2 weeks")])?
                    .call("format", &[&Value::from("Y-m-d")])?,
                this.call("createDateTime", &[&Value::from("+1 day")])?
                    .call("format", &[&Value::from("Y-m-d")])?
            ])
        } else {
            return Err(php::exception(
                "InvalidArgumentException",
                &[&php::sprintf(&[
                    &Value::from("Period \"%s\" is not supported."),
                    &this.get("period")?,
                ])?],
            )?);
        }
    };
    let start_date = list.item(&Value::from(0))?;
    let end_date = list.item(&Value::from(1))?;
    this.set("startDate", start_date.clone())?;
    this.set("endDate", end_date.clone())?;
    Ok(Value::Null)
}

/// `resolveChangePeriodInterval()`.
fn resolve_change_period_interval(this: &Value, _: &[Value]) -> Outcome {
    Ok({
        let subject = this.get("period")?;
        if same(&subject, &Value::from("year")) {
            "P1Y".into()
        } else if same(&subject, &Value::from("month")) {
            "P1M".into()
        } else if same(&subject, &Value::from("2 weeks")) {
            "P2W".into()
        } else {
            return Err(php::exception(
                "InvalidArgumentException",
                &[&php::sprintf(&[
                    &Value::from("Period \"%s\" is not supported."),
                    &this.get("period")?,
                ])?],
            )?);
        }
    })
}

/// `createDateTime()`.
fn create_date_time(this: &Value, args: &[Value]) -> Outcome {
    let datetime = &args[0];
    if this.get("clock")?.is_null() {
        return construct("DateTime", &[datetime]);
    }
    call_static(
        "DateTime",
        "createFromImmutable",
        &[&this
            .get("clock")?
            .call("now", &[])?
            .call("modify", &[datetime])?],
    )
}
