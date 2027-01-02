//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/Order`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/Order

pub mod add_to_cart_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    add_to_cart_type::declare();
}
