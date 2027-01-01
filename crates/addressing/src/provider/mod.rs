//! `sylius/sylius src/Sylius/Component/Addressing/Provider`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Addressing/Provider

pub mod province_naming_provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    province_naming_provider::declare();
}
