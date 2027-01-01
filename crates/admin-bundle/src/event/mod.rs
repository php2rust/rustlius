//! `sylius/sylius src/Sylius/Bundle/AdminBundle/Event`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Event

pub mod customer_show_menu_builder_event;
pub mod order_show_menu_builder_event;
pub mod product_menu_builder_event;
pub mod product_variant_menu_builder_event;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    customer_show_menu_builder_event::declare();
    order_show_menu_builder_event::declare();
    product_menu_builder_event::declare();
    product_variant_menu_builder_event::declare();
}
