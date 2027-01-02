//! `sylius/sylius src/Sylius/Bundle/LocaleBundle/Form/DataTransformer`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/LocaleBundle/Form/DataTransformer

pub mod locale_to_code_transformer;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    locale_to_code_transformer::declare();
}
