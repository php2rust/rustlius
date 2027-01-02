//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/Customer`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/Customer

pub mod customer_checkout_guest_type;
pub mod customer_default_address_type;
pub mod customer_guest_type;
pub mod customer_registration_type;
pub mod customer_simple_registration_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    customer_checkout_guest_type::declare();
    customer_default_address_type::declare();
    customer_guest_type::declare();
    customer_registration_type::declare();
    customer_simple_registration_type::declare();
}
