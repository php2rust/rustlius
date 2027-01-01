//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Remover`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Remover

pub mod reviewer_reviews_remover;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    reviewer_reviews_remover::declare();
}
