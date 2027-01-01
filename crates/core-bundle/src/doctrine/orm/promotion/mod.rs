//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Doctrine/ORM/Promotion`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Doctrine/ORM/Promotion

pub mod modifier;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    modifier::declare();
}
