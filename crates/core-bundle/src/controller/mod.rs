//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Controller`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Controller

pub mod order_controller;
pub mod payment_method_controller;
pub mod product_taxon_controller;
pub mod product_variant_controller;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    order_controller::declare();
    payment_method_controller::declare();
    product_taxon_controller::declare();
    product_variant_controller::declare();
}
