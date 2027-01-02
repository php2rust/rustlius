//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/CatalogPromotionAction`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/CatalogPromotionAction

pub mod channel_based_fixed_discount_action_configuration_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    channel_based_fixed_discount_action_configuration_type::declare();
}
