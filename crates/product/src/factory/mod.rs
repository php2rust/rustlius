//! `sylius/sylius src/Sylius/Component/Product/Factory`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Product/Factory

pub mod product_factory;
pub mod product_variant_factory;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    product_factory::declare();
    product_variant_factory::declare();
}
