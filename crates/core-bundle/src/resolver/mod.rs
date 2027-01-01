//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Resolver`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Resolver

pub mod customer_resolver;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    customer_resolver::declare();
}
