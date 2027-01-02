//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/Checkout`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/Checkout

pub mod address_type;
pub mod change_payment_method_type;
pub mod complete_type;
pub mod payment_type;
pub mod select_payment_type;
pub mod select_shipping_type;
pub mod shipment_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    address_type::declare();
    change_payment_method_type::declare();
    complete_type::declare();
    payment_type::declare();
    select_payment_type::declare();
    select_shipping_type::declare();
    shipment_type::declare();
}
