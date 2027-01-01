//! `TaxRate`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Model/TaxRate.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Model\TaxRate";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Component\Taxation\Model\TaxRate")
        .implements(&[r"Sylius\Component\Core\Model\TaxRateInterface"])
        .import(&[r"Sylius\Component\Addressing\Model\ZoneInterface"])
        .property("protected $zone")
        .getter("getZone(): ?ZoneInterface", "zone")
        .setter("setZone(?ZoneInterface $zone): void", "zone")
        .register();
}
