//! `sylius/sylius src/Sylius/Bundle/LocaleBundle/Doctrine`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/LocaleBundle/Doctrine

pub mod event_listener;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    event_listener::declare();
}
