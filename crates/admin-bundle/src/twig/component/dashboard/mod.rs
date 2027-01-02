//! `sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/Component/Dashboard`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/Component/Dashboard

pub mod channel_selector_component;
pub mod new_customers_component;
pub mod new_orders_component;
pub mod pending_action_count_component;
pub mod statistics_component;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    channel_selector_component::declare();
    new_customers_component::declare();
    new_orders_component::declare();
    pending_action_count_component::declare();
    statistics_component::declare();
}
