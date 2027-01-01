//! `sylius/sylius src/Sylius/Bundle/UserBundle/Exception`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UserBundle/Exception

pub mod user_not_found_exception;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    user_not_found_exception::declare();
}
