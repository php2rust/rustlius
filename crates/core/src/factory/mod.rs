//! `sylius/sylius src/Sylius/Component/Core/Factory`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Factory

pub mod address_factory;
pub mod cart_item_factory;
pub mod channel_factory;
pub mod channel_pricing_log_entry_factory;
pub mod customer_after_checkout_factory;
pub mod payment_method_factory;
pub mod promotion_action_factory;
pub mod promotion_rule_factory;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    address_factory::declare();
    cart_item_factory::declare();
    channel_factory::declare();
    channel_pricing_log_entry_factory::declare();
    customer_after_checkout_factory::declare();
    payment_method_factory::declare();
    promotion_action_factory::declare();
    promotion_rule_factory::declare();
}
