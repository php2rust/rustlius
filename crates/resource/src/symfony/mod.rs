//! `sylius/resource/Symfony`.
//!
//! Upstream: sylius/resource/Symfony

pub mod event_dispatcher;
pub mod validator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    event_dispatcher::declare();
    validator::declare();
}
