//! `ChannelPricingLogEntryFactory`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Factory/ChannelPricingLogEntryFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Factory\ChannelPricingLogEntryFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Core\Factory\ChannelPricingLogEntryFactoryInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .import(&[
            "DateTimeInterface",
            r"Sylius\Component\Core\Model\ChannelPricingInterface",
            r"Sylius\Component\Core\Model\ChannelPricingLogEntryInterface",
        ])
        .property("private string $className")
        .method("__construct(string $className)", constructor)
        .method("createNew(): object", create_new)
        .method(
            "create(\
                 ChannelPricingInterface $channelPricing, DateTimeInterface $loggedAt, int \
                 $price, ?int $originalPrice = null): ChannelPricingLogEntryInterface",
            create,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("className", args[0].clone())?;
    let class_name = &args[0];
    if !php::is_a(&[
        class_name,
        &Value::from(r"Sylius\Component\Core\Model\ChannelPricingLogEntryInterface"),
        &Value::from(true),
    ])?
    .is_truthy()
    {
        return Err(php::exception(
            "DomainException",
            &[&php::sprintf(&[
                &Value::from("This factory requires %s or its descend to be used as resource"),
                &Value::from(r"Sylius\Component\Core\Model\ChannelPricingLogEntryInterface"),
            ])?],
        )?);
    }
    Ok(Value::Null)
}

/// `createNew()`.
fn create_new(_: &Value, _: &[Value]) -> Outcome {
    Err(php::exception(
        r"Sylius\Resource\Exception\UnsupportedMethodException",
        &[&Value::from("createNew")],
    )?)
}

/// `create()`.
fn create(this: &Value, args: &[Value]) -> Outcome {
    let channel_pricing = &args[0];
    let logged_at = &args[1];
    let price = &args[2];
    let original_price = &args[3];
    let channel_pricing_log_entry = construct(
        &this.get("className")?.text()?,
        &[channel_pricing, logged_at, price, original_price],
    )?;
    Ok(channel_pricing_log_entry)
}
