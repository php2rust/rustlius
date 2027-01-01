//! `sylius/sylius src/Sylius/Component/Shipping/Resolver`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Shipping/Resolver

pub mod composite_methods_resolver;
pub mod default_shipping_method_resolver;
pub mod shipping_methods_resolver;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    composite_methods_resolver::declare();
    default_shipping_method_resolver::declare();
    shipping_methods_resolver::declare();
}
