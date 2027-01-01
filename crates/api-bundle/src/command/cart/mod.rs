//! `sylius/sylius src/Sylius/Bundle/ApiBundle/Command/Cart`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Command/Cart

pub mod add_item_to_cart;
pub mod blame_cart;
pub mod change_item_quantity_in_cart;
pub mod inform_about_cart_recalculation;
pub mod pickup_cart;
pub mod remove_item_from_cart;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    add_item_to_cart::declare();
    blame_cart::declare();
    change_item_quantity_in_cart::declare();
    inform_about_cart_recalculation::declare();
    pickup_cart::declare();
    remove_item_from_cart::declare();
}
