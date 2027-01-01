//! `sylius/sylius src/Sylius/Component/Locale/Context`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Locale/Context

pub mod composite_locale_context;
pub mod immutable_locale_context;
pub mod locale_not_found_exception;
pub mod provider_based_locale_context;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    composite_locale_context::declare();
    immutable_locale_context::declare();
    locale_not_found_exception::declare();
    provider_based_locale_context::declare();
}
