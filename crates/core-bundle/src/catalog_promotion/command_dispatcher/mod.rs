//! `sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/CommandDispatcher`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/CommandDispatcher

pub mod batched_apply_catalog_promotions_on_variants_command_dispatcher;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    batched_apply_catalog_promotions_on_variants_command_dispatcher::declare();
}
