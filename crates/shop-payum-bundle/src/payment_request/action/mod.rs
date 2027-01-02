//! `sylius/sylius src/Sylius/Bundle/PayumBundle/PaymentRequest/Action`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/PaymentRequest/Action

pub mod sylius_get_http_request_action;
pub mod sylius_render_template_action;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    sylius_get_http_request_action::declare();
    sylius_render_template_action::declare();
}
