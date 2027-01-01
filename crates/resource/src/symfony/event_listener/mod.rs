//! `sylius/resource/Symfony/EventListener`.
//!
//! Upstream: sylius/resource/Symfony/EventListener

pub mod add_format_listener;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    add_format_listener::declare();
}
