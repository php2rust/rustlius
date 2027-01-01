//! `sylius/sylius src/Sylius/Bundle/ApiBundle/Mapper`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Mapper

pub mod address_mapper;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    address_mapper::declare();
}
