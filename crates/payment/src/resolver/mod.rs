//! `sylius/sylius src/Sylius/Component/Payment/Resolver`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Payment/Resolver

pub mod composite_methods_resolver;
pub mod default_payment_method_resolver;
pub mod payment_methods_resolver;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    composite_methods_resolver::declare();
    default_payment_method_resolver::declare();
    payment_methods_resolver::declare();
}
