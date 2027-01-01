//! `sylius/sylius src/Sylius/Component/Addressing/Converter`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Addressing/Converter

pub mod country_name_converter;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    country_name_converter::declare();
}
