//! `payum/core Payum/Core/Bridge/Twig/Action`.
//!
//! Upstream: payum/core Payum/Core/Bridge/Twig/Action

pub mod render_template_action;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    render_template_action::declare();
}
