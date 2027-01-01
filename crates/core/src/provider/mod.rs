//! `sylius/sylius src/Sylius/Component/Core/Provider`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Provider

pub mod active_promotions_by_channel_provider;
pub mod channel_based_locale_provider;
pub mod product_variant_map;
pub mod translation_locale_provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    active_promotions_by_channel_provider::declare();
    channel_based_locale_provider::declare();
    product_variant_map::declare();
    translation_locale_provider::declare();
}
