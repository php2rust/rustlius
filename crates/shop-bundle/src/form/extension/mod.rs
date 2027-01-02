//! `sylius/sylius src/Sylius/Bundle/ShopBundle/Form/Extension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Form/Extension

pub mod channel_type_extension;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    channel_type_extension::declare();
}
