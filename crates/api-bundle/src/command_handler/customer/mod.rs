//! `sylius/sylius src/Sylius/Bundle/ApiBundle/CommandHandler/Customer`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/CommandHandler/Customer

pub mod remove_shop_user_handler;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    remove_shop_user_handler::declare();
}
