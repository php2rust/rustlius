//! `sylius/sylius src/Sylius/Bundle/LocaleBundle/Context`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/LocaleBundle/Context

pub mod request_based_locale_context;
pub mod request_header_based_locale_context;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    request_based_locale_context::declare();
    request_header_based_locale_context::declare();
}
