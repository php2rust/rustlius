//! `sylius/sylius src/Sylius/Bundle/ReviewBundle/Doctrine/ORM`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ReviewBundle/Doctrine/ORM

pub mod subscriber;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    subscriber::declare();
}
