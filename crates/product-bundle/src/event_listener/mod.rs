//! `sylius/sylius src/Sylius/Bundle/ProductBundle/EventListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ProductBundle/EventListener

pub mod select_product_attribute_choice_remove_listener;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    select_product_attribute_choice_remove_listener::declare();
}
