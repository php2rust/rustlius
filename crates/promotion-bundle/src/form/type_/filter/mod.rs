//! `sylius/sylius src/Sylius/Bundle/PromotionBundle/Form/Type/Filter`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PromotionBundle/Form/Type/Filter

pub mod price_range_filter_configuration_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    price_range_filter_configuration_type::declare();
}
