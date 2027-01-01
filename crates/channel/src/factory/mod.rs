//! `sylius/sylius src/Sylius/Component/Channel/Factory`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Channel/Factory

pub mod channel_factory;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    channel_factory::declare();
}
