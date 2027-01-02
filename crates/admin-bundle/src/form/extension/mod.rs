//! `sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Extension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Extension

pub mod promotion;
pub mod promotion_type_extension;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    promotion::declare();
    promotion_type_extension::declare();
}
