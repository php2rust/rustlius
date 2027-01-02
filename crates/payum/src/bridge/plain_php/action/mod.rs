//! `payum/core Payum/Core/Bridge/PlainPhp/Action`.
//!
//! Upstream: payum/core Payum/Core/Bridge/PlainPhp/Action

pub mod get_http_request_action;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    get_http_request_action::declare();
}
