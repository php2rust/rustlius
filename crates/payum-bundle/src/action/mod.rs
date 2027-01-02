//! `payum/payum-bundle/Action`.
//!
//! Upstream: payum/payum-bundle/Action

pub mod get_http_request_action;
pub mod obtain_credit_card_action;
pub mod render_template_action;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    get_http_request_action::declare();
    obtain_credit_card_action::declare();
    render_template_action::declare();
}
