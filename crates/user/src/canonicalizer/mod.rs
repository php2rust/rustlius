//! `sylius/sylius src/Sylius/Component/User/Canonicalizer`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/User/Canonicalizer

pub mod canonicalizer;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    canonicalizer::declare();
}
