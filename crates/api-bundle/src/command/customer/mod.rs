//! `sylius/sylius src/Sylius/Bundle/ApiBundle/Command/Customer`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Command/Customer

pub mod remove_shop_user;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    remove_shop_user::declare();
}
