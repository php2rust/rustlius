//! `sylius/sylius src/Sylius/Bundle/InventoryBundle/Twig`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/InventoryBundle/Twig

pub mod inventory_extension;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    inventory_extension::declare();
}
