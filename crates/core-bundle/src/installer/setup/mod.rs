//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Installer/Setup`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Installer/Setup

pub mod channel_default_tax_zone_setup;
pub mod channel_setup;
pub mod country_setup;
pub mod currency_setup;
pub mod locale_setup;
pub mod zone_setup;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    channel_default_tax_zone_setup::declare();
    channel_setup::declare();
    country_setup::declare();
    currency_setup::declare();
    locale_setup::declare();
    zone_setup::declare();
}
