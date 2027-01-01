//! `sylius/sylius src/Sylius/Bundle/ChannelBundle/Doctrine/ORM`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ChannelBundle/Doctrine/ORM

pub mod channel_repository;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    channel_repository::declare();
}
