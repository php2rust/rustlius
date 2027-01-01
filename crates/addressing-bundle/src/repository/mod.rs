//! `sylius/sylius src/Sylius/Bundle/AddressingBundle/Repository`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AddressingBundle/Repository

pub mod zone_repository;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    zone_repository::declare();
}
