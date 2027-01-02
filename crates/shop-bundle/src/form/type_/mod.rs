//! `sylius/sylius src/Sylius/Bundle/ShopBundle/Form/Type`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Form/Type

pub mod add_to_cart_type;
pub mod address_type;
pub mod cart_item_type;
pub mod cart_type;
pub mod checkout;
pub mod customer_default_address_type;
pub mod customer_profile_type;
pub mod customer_registration_type;
pub mod product;
pub mod shop_user_registration_type;
pub mod user_change_password_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    add_to_cart_type::declare();
    address_type::declare();
    cart_item_type::declare();
    cart_type::declare();
    checkout::declare();
    customer_default_address_type::declare();
    customer_profile_type::declare();
    customer_registration_type::declare();
    product::declare();
    shop_user_registration_type::declare();
    user_change_password_type::declare();
}
