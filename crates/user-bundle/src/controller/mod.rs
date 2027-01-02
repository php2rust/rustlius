//! `sylius/sylius src/Sylius/Bundle/UserBundle/Controller`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UserBundle/Controller

pub mod user_controller;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    user_controller::declare();
}
