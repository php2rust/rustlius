//! `sylius/sylius src/Sylius/Bundle/CoreBundle/PriceHistory/EventListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/PriceHistory/EventListener

pub mod channel_pricing_log_entry_event_listener;
pub mod on_flush_entity_observer_listener;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    channel_pricing_log_entry_event_listener::declare();
    on_flush_entity_observer_listener::declare();
}
