//! `sylius/sylius src/Sylius/Component/Core/Promotion/Filter`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Promotion/Filter

pub mod price_range_filter;
pub mod product_filter;
pub mod taxon_filter;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    price_range_filter::declare();
    product_filter::declare();
    taxon_filter::declare();
}
