//! `sylius/sylius src/Sylius/Bundle/PromotionBundle/Form`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PromotionBundle/Form

pub mod data_transformer;
pub mod type_;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    data_transformer::declare();
    type_::declare();
}
