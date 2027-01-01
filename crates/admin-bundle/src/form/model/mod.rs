//! `sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Model`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Model

pub mod password_reset;
pub mod password_reset_request;

/// Registers the classes.
pub(crate) fn declare() {
    password_reset::declare();
    password_reset_request::declare();
}
