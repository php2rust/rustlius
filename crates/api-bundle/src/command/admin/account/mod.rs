//! `sylius/sylius src/Sylius/Bundle/ApiBundle/Command/Admin/Account`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Command/Admin/Account

pub mod reset_password;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    reset_password::declare();
}
