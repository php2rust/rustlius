//! `sylius/sylius src/Sylius/Bundle/AddressingBundle/Twig`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AddressingBundle/Twig

pub mod country_name_extension;
pub mod province_naming_extension;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    country_name_extension::declare();
    province_naming_extension::declare();
}
