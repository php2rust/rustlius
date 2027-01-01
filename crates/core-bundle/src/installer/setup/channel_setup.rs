//! `ChannelSetup`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Installer/Setup/ChannelSetup.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Installer\Setup\ChannelSetup";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\CoreBundle\Installer\Setup\ChannelSetupInterface"])
        .import(&[
            r"Doctrine\Persistence\ObjectManager",
            r"Sylius\Component\Addressing\Model\CountryInterface",
            r"Sylius\Component\Currency\Model\CurrencyInterface",
            r"Sylius\Component\Locale\Model\LocaleInterface",
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .property("private RepositoryInterface $channelRepository")
        .property("private FactoryInterface $channelFactory")
        .property("private ObjectManager $channelManager")
        .method(
            "__construct(\
                 RepositoryInterface $channelRepository, FactoryInterface $channelFactory, \
                 ObjectManager $channelManager)",
            constructor,
        )
        .method(
            "setup(\
                 LocaleInterface $locale, CurrencyInterface $currency, ?CountryInterface \
                 $country = null): void",
            setup,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("channelRepository", args[0].clone())?;
    this.set("channelFactory", args[1].clone())?;
    this.set("channelManager", args[2].clone())?;
    Ok(Value::Null)
}

/// `setup()`.
fn setup(this: &Value, args: &[Value]) -> Outcome {
    let locale = &args[0];
    let currency = &args[1];
    let country = &args[2];
    let mut channel = this
        .get("channelRepository")?
        .call("findOneBy", &[&Value::from(PhpArray::new())])?;
    if channel.is_null() {
        channel = this.get("channelFactory")?.call("createNew", &[])?;
        channel.call("setCode", &[&Value::from("default")])?;
        channel.call("setName", &[&Value::from("Default")])?;
        channel.call(
            "setTaxCalculationStrategy",
            &[&Value::from("order_items_based")],
        )?;
        this.get("channelManager")?.call("persist", &[&channel])?;
    }
    channel.call("addCurrency", &[currency])?;
    channel.call("setBaseCurrency", &[currency])?;
    channel.call("addLocale", &[locale])?;
    channel.call("setDefaultLocale", &[locale])?;
    if !country.is_null() {
        channel.call("addCountry", &[country])?;
    }
    this.get("channelManager")?.call("flush", &[])?;
    Ok(Value::Null)
}
