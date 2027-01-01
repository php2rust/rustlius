//! `sylius/sylius src/Sylius/Bundle/LocaleBundle/Listener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/LocaleBundle/Listener

pub mod request_locale_setter;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    request_locale_setter::declare();
}
