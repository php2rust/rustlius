//! `sylius/resource/Symfony/Validator`.
//!
//! Upstream: sylius/resource/Symfony/Validator

pub mod event_listener;
pub mod exception;
pub mod state;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    event_listener::declare();
    exception::declare();
    state::declare();
}
