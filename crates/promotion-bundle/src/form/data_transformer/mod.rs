//! `sylius/sylius src/Sylius/Bundle/PromotionBundle/Form/DataTransformer`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PromotionBundle/Form/DataTransformer

pub mod money_int_to_localized_string_transformer;
pub mod percent_float_to_localized_string_transformer;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    money_int_to_localized_string_transformer::declare();
    percent_float_to_localized_string_transformer::declare();
}
