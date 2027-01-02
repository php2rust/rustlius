//! `sylius/sylius src/Sylius/Bundle/PayumBundle/PaymentRequest/Resolver`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/PaymentRequest/Resolver

pub mod doctrine_proxy_object_resolver;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    doctrine_proxy_object_resolver::declare();
}
