//! `sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion

pub mod announcer;
pub mod applicator;
pub mod calculator;
pub mod checker;
pub mod command;
pub mod command_dispatcher;
pub mod command_handler;
pub mod discount_application_criteria;
pub mod event_listener;
pub mod listener;
pub mod processor;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    announcer::declare();
    applicator::declare();
    calculator::declare();
    checker::declare();
    command::declare();
    command_dispatcher::declare();
    command_handler::declare();
    discount_application_criteria::declare();
    event_listener::declare();
    listener::declare();
    processor::declare();
}
