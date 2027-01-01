//! `sylius/resource/Symfony/Controller`.
//!
//! Upstream: sylius/resource/Symfony/Controller

pub mod main_controller;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    main_controller::declare();
}
