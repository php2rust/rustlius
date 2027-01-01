//! `sylius/sylius src/Sylius/Component/Currency/Converter`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Currency/Converter

pub mod currency_converter;
pub mod currency_name_converter;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    currency_converter::declare();
    currency_name_converter::declare();
}
