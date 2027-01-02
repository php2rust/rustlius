//! `sylius/sylius src/Sylius/Bundle/ShopBundle/Grid/Account`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Grid/Account

pub mod order_grid;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    order_grid::declare();
}
