//! `payum/payum-bundle/Reply`.
//!
//! Upstream: payum/payum-bundle/Reply

pub mod http_response;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    http_response::declare();
}
