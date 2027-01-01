//! `sylius/sylius src/Sylius/Bundle/PromotionBundle/Validator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PromotionBundle/Validator

pub mod catalog_promotion_action_group_validator;
pub mod catalog_promotion_action_type_validator;
pub mod catalog_promotion_scope_group_validator;
pub mod catalog_promotion_scope_type_validator;
pub mod comparison_operator_exists_validator;
pub mod constraints;
pub mod coupon_generation_amount_validator;
pub mod promotion_action_group_validator;
pub mod promotion_action_type_validator;
pub mod promotion_date_range_validator;
pub mod promotion_not_coupon_based_validator;
pub mod promotion_rule_group_validator;
pub mod promotion_rule_type_validator;
pub mod promotion_subject_coupon_validator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    catalog_promotion_action_group_validator::declare();
    catalog_promotion_action_type_validator::declare();
    catalog_promotion_scope_group_validator::declare();
    catalog_promotion_scope_type_validator::declare();
    comparison_operator_exists_validator::declare();
    constraints::declare();
    coupon_generation_amount_validator::declare();
    promotion_action_group_validator::declare();
    promotion_action_type_validator::declare();
    promotion_date_range_validator::declare();
    promotion_not_coupon_based_validator::declare();
    promotion_rule_group_validator::declare();
    promotion_rule_type_validator::declare();
    promotion_subject_coupon_validator::declare();
}
