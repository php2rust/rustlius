//! `sylius/sylius src/Sylius/Component/Core/Promotion/Updater`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Promotion/Updater

pub mod rule;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    rule::declare();
}
