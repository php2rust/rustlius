//! `sylius/sylius src/Sylius/Bundle/PromotionBundle/Form/Type`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PromotionBundle/Form/Type

pub mod abstract_configurable_promotion_element_type;
pub mod action;
pub mod catalog_promotion_action;
pub mod catalog_promotion_action_type;
pub mod catalog_promotion_scope_type;
pub mod catalog_promotion_translation_type;
pub mod catalog_promotion_type;
pub mod core;
pub mod filter;
pub mod promotion_action_choice_type;
pub mod promotion_action_collection_type;
pub mod promotion_action_type;
pub mod promotion_coupon_generator_instruction_type;
pub mod promotion_coupon_to_code_type;
pub mod promotion_coupon_type;
pub mod promotion_filter_collection_type;
pub mod promotion_rule_choice_type;
pub mod promotion_rule_collection_type;
pub mod promotion_rule_type;
pub mod promotion_translation_type;
pub mod promotion_type;
pub mod rule;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    abstract_configurable_promotion_element_type::declare();
    action::declare();
    catalog_promotion_action::declare();
    catalog_promotion_action_type::declare();
    catalog_promotion_scope_type::declare();
    catalog_promotion_translation_type::declare();
    catalog_promotion_type::declare();
    core::declare();
    filter::declare();
    promotion_action_choice_type::declare();
    promotion_action_collection_type::declare();
    promotion_action_type::declare();
    promotion_coupon_generator_instruction_type::declare();
    promotion_coupon_to_code_type::declare();
    promotion_coupon_type::declare();
    promotion_filter_collection_type::declare();
    promotion_rule_choice_type::declare();
    promotion_rule_collection_type::declare();
    promotion_rule_type::declare();
    promotion_translation_type::declare();
    promotion_type::declare();
    rule::declare();
}
