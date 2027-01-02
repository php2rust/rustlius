//! `sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Extension/Promotion`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Extension/Promotion

pub mod action;
pub mod promotion_action_type_extension;
pub mod promotion_rule_type_extension;
pub mod rule;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    action::declare();
    promotion_action_type_extension::declare();
    promotion_rule_type_extension::declare();
    rule::declare();
}
