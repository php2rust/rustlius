//! `ChannelsCurrenciesExtension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/ChannelsCurrenciesExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Twig\ChannelsCurrenciesExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Twig\Extension\AbstractExtension")
        .import(&[r"Sylius\Component\Channel\Repository\ChannelRepositoryInterface"])
        .property("private ChannelRepositoryInterface $channelRepository")
        .method(
            "__construct(ChannelRepositoryInterface $channelRepository)",
            constructor,
        )
        .method("getFunctions(): array", get_functions)
        .method("getAllCurrencies(): array", get_all_currencies)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("channelRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `getFunctions()`.
fn get_functions(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![construct(
        r"Twig\TwigFunction",
        &[
            &Value::from("sylius_channels_currencies"),
            &Value::from(php_array![this.clone(), "getAllCurrencies"])
        ]
    )?]))
}

/// `getAllCurrencies()`.
fn get_all_currencies(this: &Value, _: &[Value]) -> Outcome {
    let mut currencies = Value::from(PhpArray::new());
    for (_, channel) in this
        .get("channelRepository")?
        .call("findAll", &[])?
        .pairs()?
    {
        php::assign(
            &mut currencies,
            &[Some(channel.call("getCode", &[])?)],
            channel.call("getBaseCurrency", &[])?.call("getCode", &[])?,
        )?;
    }
    Ok(currencies)
}
