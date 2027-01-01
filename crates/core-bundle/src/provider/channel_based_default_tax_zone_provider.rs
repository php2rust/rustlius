//! `ChannelBasedDefaultTaxZoneProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Provider/ChannelBasedDefaultTaxZoneProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Provider\ChannelBasedDefaultTaxZoneProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Core\Provider\ZoneProviderInterface"])
        .import(&[
            r"Sylius\Component\Addressing\Model\ZoneInterface",
            r"Sylius\Component\Core\Model\OrderInterface",
        ])
        .method("getZone(OrderInterface $order): ?ZoneInterface", get_zone)
        .register();
}

/// `getZone()`.
fn get_zone(_: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    order
        .call("getChannel", &[])?
        .call("getDefaultTaxZone", &[])
}
