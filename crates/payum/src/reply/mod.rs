//! `payum/core Payum/Core/Reply`.
//!
//! Upstream: payum/core Payum/Core/Reply

pub mod base;
pub mod base_model_aware;
pub mod http_post_redirect;
pub mod http_redirect;
pub mod http_response;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    base::declare();
    base_model_aware::declare();
    http_response::declare();
    http_post_redirect::declare();
    http_redirect::declare();
}
