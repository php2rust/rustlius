//! `FastestDeliveryTimeProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Provider/FastestDeliveryTimeProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Provider\FastestDeliveryTimeProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\CoreBundle\Provider\DeliveryTimeProviderInterface"])
        .import(&[
            r"Sylius\Component\Channel\Model\ChannelInterface",
            r"Sylius\Component\Core\Repository\ShippingMethodRepositoryInterface",
        ])
        .property("private readonly ShippingMethodRepositoryInterface $shippingMethodRepository")
        .method(
            "__construct(ShippingMethodRepositoryInterface $shippingMethodRepository)",
            constructor,
        )
        .method(
            "provide(ChannelInterface $channel, array $context = []): ?array",
            provide,
        )
        .method(
            "private normalizeDeliveryRange(?int $minDays, ?int $maxDays): ?array",
            normalize_delivery_range,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("shippingMethodRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `provide()`.
fn provide(this: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    if !channel.is_a(r"Sylius\Component\Core\Model\ChannelInterface") {
        return Ok(Value::Null);
    }
    let methods = this
        .get("shippingMethodRepository")?
        .call("findEnabledForChannel", &[channel])?;
    let mut best = Value::Null;
    for (_, method) in methods.pairs()? {
        let range = this.call(
            "normalizeDeliveryRange",
            &[
                &method.call("getMinDeliveryTimeDays", &[])?,
                &method.call("getMaxDeliveryTimeDays", &[])?,
            ],
        )?;
        if range.is_null() {
            continue;
        }
        let list = range.clone();
        let minimum_days = list.item(&Value::from(0))?;
        let maximum_days = list.item(&Value::from(1))?;
        if best.is_null()
            || ops::less(&maximum_days, &best.item(&Value::from("maximumDays"))?)
            || (same(&maximum_days, &best.item(&Value::from("maximumDays"))?)
                && ops::less(&minimum_days, &best.item(&Value::from("minimumDays"))?))
        {
            best = Value::from(
                php_array!["minimumDays" => minimum_days.clone(), "maximumDays" => maximum_days.clone()],
            );
        }
    }
    Ok(best)
}

/// `normalizeDeliveryRange()`.
fn normalize_delivery_range(_: &Value, args: &[Value]) -> Outcome {
    let min_days = &args[0];
    let max_days = &args[1];
    if min_days.is_null() && max_days.is_null() {
        return Ok(Value::Null);
    }
    if !min_days.is_null() && !max_days.is_null() {
        return Ok(Value::from(php_array![
            php::min(&[min_days, max_days])?,
            php::max(&[min_days, max_days])?
        ]));
    }
    let value = match min_days.clone() {
        Value::Null => match max_days.clone() {
            Value::Null => Value::from(0),
            value => value,
        },
        value => value,
    };
    Ok(Value::from(php_array![value.clone(), value.clone()]))
}
