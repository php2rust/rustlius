//! `sylius/sylius src/Sylius/Bundle/LocaleBundle/Form`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/LocaleBundle/Form

pub mod data_transformer;
pub mod type_;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    data_transformer::declare();
    type_::declare();
}
