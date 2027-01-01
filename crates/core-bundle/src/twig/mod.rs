//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Twig`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Twig

pub mod bundle_loaded_checker_extension;
pub mod channel_url_extension;
pub mod checkout_steps_extension;
pub mod csrf_protection_enabled_extension;
pub mod price_extension;
pub mod product_translation_extension;
pub mod product_variants_map_extension;
pub mod variant_resolver_extension;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    bundle_loaded_checker_extension::declare();
    channel_url_extension::declare();
    checkout_steps_extension::declare();
    csrf_protection_enabled_extension::declare();
    price_extension::declare();
    product_translation_extension::declare();
    product_variants_map_extension::declare();
    variant_resolver_extension::declare();
}
