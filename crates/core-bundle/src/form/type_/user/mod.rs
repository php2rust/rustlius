//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/User`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/User

pub mod admin_user_type;
pub mod avatar_image_type;
pub mod shop_user_registration_type;
pub mod shop_user_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    admin_user_type::declare();
    avatar_image_type::declare();
    shop_user_registration_type::declare();
    shop_user_type::declare();
}
