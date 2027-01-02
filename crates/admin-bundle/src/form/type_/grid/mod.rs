//! `sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Type/Grid`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Type/Grid

pub mod filter;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    filter::declare();
}
