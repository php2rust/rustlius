//! `sylius/sylius src/Sylius/Bundle/ChannelBundle/Doctrine`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ChannelBundle/Doctrine

pub mod orm;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    orm::declare();
}
