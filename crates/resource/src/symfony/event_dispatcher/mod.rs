//! `sylius/resource/Symfony/EventDispatcher`.
//!
//! Upstream: sylius/resource/Symfony/EventDispatcher

pub mod generic_event;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    generic_event::declare();
}
