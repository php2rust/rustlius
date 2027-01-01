//! `sylius/sylius src/Sylius/Component/Taxation/Resolver`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Taxation/Resolver

pub mod tax_rate_resolver;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    tax_rate_resolver::declare();
}
