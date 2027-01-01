//! `sylius/sylius src/Sylius/Component/Core/Resolver`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Resolver

pub mod channel_based_payment_methods_resolver;
pub mod default_payment_method_resolver;
pub mod eligible_default_shipping_method_resolver;
pub mod taxation_address_resolver;
pub mod zone_and_channel_based_shipping_methods_resolver;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    channel_based_payment_methods_resolver::declare();
    default_payment_method_resolver::declare();
    eligible_default_shipping_method_resolver::declare();
    taxation_address_resolver::declare();
    zone_and_channel_based_shipping_methods_resolver::declare();
}
