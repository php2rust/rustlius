//! `sylius/sylius src/Sylius/Bundle/ApiBundle/Modifier`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Modifier

pub mod order_address_modifier;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    order_address_modifier::declare();
}
