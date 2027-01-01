//! `sylius/sylius src/Sylius/Bundle/PromotionBundle/Validator/Constraints`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PromotionBundle/Validator/Constraints

pub mod catalog_promotion_action_group;
pub mod catalog_promotion_action_type;
pub mod catalog_promotion_scope_group;
pub mod catalog_promotion_scope_type;
pub mod comparison_operator_exists;
pub mod coupon_possible_generation_amount;
pub mod promotion_action_group;
pub mod promotion_action_type;
pub mod promotion_date_range;
pub mod promotion_not_coupon_based;
pub mod promotion_rule_group;
pub mod promotion_rule_type;
pub mod promotion_subject_coupon;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    catalog_promotion_action_group::declare();
    catalog_promotion_action_type::declare();
    catalog_promotion_scope_group::declare();
    catalog_promotion_scope_type::declare();
    comparison_operator_exists::declare();
    coupon_possible_generation_amount::declare();
    promotion_action_group::declare();
    promotion_action_type::declare();
    promotion_date_range::declare();
    promotion_not_coupon_based::declare();
    promotion_rule_group::declare();
    promotion_rule_type::declare();
    promotion_subject_coupon::declare();
}
