//! `sylius/sylius src/Sylius/Bundle/AttributeBundle/Form`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AttributeBundle/Form

pub mod type_;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    type_::declare();
}
