//! `sylius/sylius src/Sylius/Component/Core/Filesystem`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Filesystem

pub mod adapter;
pub mod exception;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    adapter::declare();
    exception::declare();
}
