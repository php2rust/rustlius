//! `sylius/sylius src/Sylius/Bundle/AdminBundle/Command`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Command

pub mod create_admin_user;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    create_admin_user::declare();
}
