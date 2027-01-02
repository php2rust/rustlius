//! `sylius/sylius src/Sylius/Bundle/ReviewBundle/Form/Type`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ReviewBundle/Form/Type

pub mod review_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    review_type::declare();
}
