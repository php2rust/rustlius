//! `payum/payum-bundle/Event`.
//!
//! Upstream: payum/payum-bundle/Event

pub mod execute_event;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    execute_event::declare();
}
