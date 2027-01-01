//! `sylius/sylius src/Sylius/Bundle/UserBundle/Authentication`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UserBundle/Authentication

pub mod authentication_failure_handler;
pub mod authentication_success_handler;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    authentication_failure_handler::declare();
    authentication_success_handler::declare();
}
