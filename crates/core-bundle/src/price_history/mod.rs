//! `sylius/sylius src/Sylius/Bundle/CoreBundle/PriceHistory`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/PriceHistory

pub mod command;
pub mod command_dispatcher;
pub mod command_handler;
pub mod entity_observer;
pub mod event;
pub mod event_listener;
pub mod logger;
pub mod processor;
pub mod remover;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    command::declare();
    command_dispatcher::declare();
    command_handler::declare();
    entity_observer::declare();
    event::declare();
    event_listener::declare();
    logger::declare();
    processor::declare();
    remover::declare();
}
