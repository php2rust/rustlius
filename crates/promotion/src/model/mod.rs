//! The models.

pub mod catalog_promotion;
pub mod catalog_promotion_action;
pub mod catalog_promotion_scope;
pub mod catalog_promotion_states;
pub mod catalog_promotion_transitions;
pub mod catalog_promotion_translation;
pub mod promotion;
pub mod promotion_action;
pub mod promotion_coupon;
pub mod promotion_rule;
pub mod promotion_translation;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    catalog_promotion::declare();
    catalog_promotion_action::declare();
    catalog_promotion_scope::declare();
    catalog_promotion_states::declare();
    catalog_promotion_transitions::declare();
    catalog_promotion_translation::declare();
    promotion::declare();
    promotion_action::declare();
    promotion_coupon::declare();
    promotion_rule::declare();
    promotion_translation::declare();
}
