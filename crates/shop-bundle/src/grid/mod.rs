//! `sylius/sylius src/Sylius/Bundle/ShopBundle/Grid`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Grid

pub mod account;
pub mod product_grid;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    account::declare();
    product_grid::declare();
}
