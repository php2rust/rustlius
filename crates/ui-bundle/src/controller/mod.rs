//! `sylius/sylius src/Sylius/Bundle/UiBundle/Controller`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UiBundle/Controller

pub mod security_controller;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    security_controller::declare();
}
