//! `sylius/sylius src/Sylius/Component/Core/Grid`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Grid

pub mod filter;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    filter::declare();
}
