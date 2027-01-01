//! `ShippingMethodUpdater`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/ShippingMethod/Updater/ShippingMethodUpdater.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\ShippingMethod\Updater\ShippingMethodUpdater";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Component\Core\ShippingMethod\Updater\ChannelAwareShippingMethodUpdaterInterface"])
.import(&[r"Doctrine\ORM\EntityManagerInterface", r"Sylius\Component\Core\Repository\ShippingMethodRepositoryInterface"])
.property("private ShippingMethodRepositoryInterface $shippingMethodRepository")
.property("private EntityManagerInterface $entityManager")
.method("__construct(\
                 ShippingMethodRepositoryInterface $shippingMethodRepository, \
                 EntityManagerInterface $entityManager)", constructor)
.method("removeChannelConfigurationFromShippingMethods(string $channelCode): void", remove_channel_configuration_from_shipping_methods)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("shippingMethodRepository", args[0].clone())?;
    this.set("entityManager", args[1].clone())?;
    Ok(Value::Null)
}

/// `removeChannelConfigurationFromShippingMethods()`.
fn remove_channel_configuration_from_shipping_methods(this: &Value, args: &[Value]) -> Outcome {
    let channel_code = &args[0];
    let shipping_methods = this
        .get("shippingMethodRepository")?
        .call("findByChannelCodeInConfiguration", &[channel_code])?;
    for (_, shipping_method) in shipping_methods.pairs()? {
        let mut configuration = shipping_method.call("getConfiguration", &[])?;
        php::unset(&mut configuration, channel_code)?;
        shipping_method.call("setConfiguration", &[&configuration])?;
    }
    this.get("entityManager")?.call("flush", &[])?;
    Ok(Value::Null)
}
