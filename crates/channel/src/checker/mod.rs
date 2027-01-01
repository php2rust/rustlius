//! `sylius/sylius src/Sylius/Component/Channel/Checker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Channel/Checker

pub mod channel_deletion_checker;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    channel_deletion_checker::declare();
}
