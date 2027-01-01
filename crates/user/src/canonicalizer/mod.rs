//! `sylius/sylius src/Sylius/Component/User/Canonicalizer`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/User/Canonicalizer

#[expect(
    clippy::module_inception,
    reason = "the class has the name of its namespace"
)]
pub mod canonicalizer;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    canonicalizer::declare();
}
