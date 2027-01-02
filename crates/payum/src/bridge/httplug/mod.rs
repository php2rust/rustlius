//! `payum/core Payum/Core/Bridge/Httplug`.
//!
//! Upstream: payum/core Payum/Core/Bridge/Httplug

pub mod httplug_client;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    httplug_client::declare();
}
