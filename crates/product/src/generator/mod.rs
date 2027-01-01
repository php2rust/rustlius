//! `sylius/sylius src/Sylius/Component/Product/Generator`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Product/Generator

pub mod cartesian_set_builder;
pub mod product_variant_generator;
pub mod slug_generator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    cartesian_set_builder::declare();
    product_variant_generator::declare();
    slug_generator::declare();
}
