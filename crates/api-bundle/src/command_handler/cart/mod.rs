//! `sylius/sylius src/Sylius/Bundle/ApiBundle/CommandHandler/Cart`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/CommandHandler/Cart

pub mod add_item_to_cart_handler;
pub mod blame_cart_handler;
pub mod change_item_quantity_in_cart_handler;
pub mod inform_about_cart_recalculation_handler;
pub mod pickup_cart_handler;
pub mod remove_item_from_cart_handler;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    add_item_to_cart_handler::declare();
    blame_cart_handler::declare();
    change_item_quantity_in_cart_handler::declare();
    inform_about_cart_recalculation_handler::declare();
    pickup_cart_handler::declare();
    remove_item_from_cart_handler::declare();
}
