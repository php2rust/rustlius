//! `sylius/sylius src/Sylius/Component/Addressing/Factory`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Addressing/Factory

pub mod zone_factory;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    zone_factory::declare();
}
