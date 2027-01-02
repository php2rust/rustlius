//! `payum/core Payum/Core/Bridge/Symfony/Reply`.
//!
//! Upstream: payum/core Payum/Core/Bridge/Symfony/Reply

pub mod http_response;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    http_response::declare();
}
