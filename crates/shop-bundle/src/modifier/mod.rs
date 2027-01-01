//! `sylius/sylius src/Sylius/Bundle/ShopBundle/Modifier`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Modifier

pub mod default_address_form_values_modifier;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    default_address_form_values_modifier::declare();
}
