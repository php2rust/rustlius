//! `knplabs/knp-menu-bundle src/Provider`.
//!
//! Upstream: knplabs/knp-menu-bundle src/Provider

pub mod array_access_provider;
pub mod builder_alias_provider;
pub mod chain_provider;
pub mod lazy_provider;
pub mod psr_provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    array_access_provider::declare();
    builder_alias_provider::declare();
    chain_provider::declare();
    lazy_provider::declare();
    psr_provider::declare();
}
