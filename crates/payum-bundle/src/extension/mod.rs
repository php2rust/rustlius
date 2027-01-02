//! `payum/payum-bundle/Extension`.
//!
//! Upstream: payum/payum-bundle/Extension

pub mod event_dispatcher_extension;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    event_dispatcher_extension::declare();
}
