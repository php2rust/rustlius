//! `sylius/sylius src/Sylius/Bundle/LocaleBundle/Doctrine/EventListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/LocaleBundle/Doctrine/EventListener

pub mod locale_modification_listener;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    locale_modification_listener::declare();
}
