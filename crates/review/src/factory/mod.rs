//! `sylius/sylius src/Sylius/Component/Review/Factory`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Review/Factory

pub mod review_factory;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    review_factory::declare();
}
