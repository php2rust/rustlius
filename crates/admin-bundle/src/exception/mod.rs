//! `sylius/sylius src/Sylius/Bundle/AdminBundle/Exception`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Exception

pub mod create_admin_user_failed_exception;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    create_admin_user_failed_exception::declare();
}
