//! `sylius/sylius src/Sylius/Component/Product/Resolver`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Product/Resolver

pub mod available_product_option_values_resolver;
pub mod composite_product_variant_resolver;
pub mod default_product_variant_resolver;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    available_product_option_values_resolver::declare();
    composite_product_variant_resolver::declare();
    default_product_variant_resolver::declare();
}
