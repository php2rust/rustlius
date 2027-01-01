//! `sylius/sylius src/Sylius/Component/Core/Promotion/Action`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Promotion/Action

pub mod discount_promotion_action_command;
pub mod fixed_discount_promotion_action_command;
pub mod per_channel_promotion_action_command;
pub mod percentage_discount_promotion_action_command;
pub mod shipping_percentage_discount_promotion_action_command;
pub mod unit_discount_promotion_action_command;
pub mod unit_fixed_discount_promotion_action_command;
pub mod unit_percentage_discount_promotion_action_command;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    discount_promotion_action_command::declare();
    fixed_discount_promotion_action_command::declare();
    per_channel_promotion_action_command::declare();
    percentage_discount_promotion_action_command::declare();
    shipping_percentage_discount_promotion_action_command::declare();
    unit_discount_promotion_action_command::declare();
    unit_fixed_discount_promotion_action_command::declare();
    unit_percentage_discount_promotion_action_command::declare();
}
