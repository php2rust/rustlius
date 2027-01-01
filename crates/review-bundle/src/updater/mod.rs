//! `sylius/sylius src/Sylius/Bundle/ReviewBundle/Updater`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ReviewBundle/Updater

pub mod average_rating_updater;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    average_rating_updater::declare();
}
