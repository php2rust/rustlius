//! `sylius/resource/Symfony/EventDispatcher`.
//!
//! Upstream: sylius/resource/Symfony/EventDispatcher

pub mod generic_event;
pub mod operation_event;
pub mod operation_event_dispatcher;
pub mod operation_event_handler;
pub mod state;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    generic_event::declare();
    operation_event::declare();
    operation_event_dispatcher::declare();
    operation_event_handler::declare();
    state::declare();
}
