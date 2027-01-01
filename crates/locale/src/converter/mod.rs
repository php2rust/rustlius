//! `sylius/sylius src/Sylius/Component/Locale/Converter`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Locale/Converter

pub mod locale_converter;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    locale_converter::declare();
}
