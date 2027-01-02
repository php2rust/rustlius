//! `sylius/sylius src/Sylius/Bundle/ShopBundle/Form`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Form

pub mod extension;
pub mod type_;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    extension::declare();
    type_::declare();
}
