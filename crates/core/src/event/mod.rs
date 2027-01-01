//! `sylius/sylius src/Sylius/Component/Core/Event`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Event

pub mod product_created;
pub mod product_updated;
pub mod product_variant_created;
pub mod product_variant_updated;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    product_created::declare();
    product_updated::declare();
    product_variant_created::declare();
    product_variant_updated::declare();
}
