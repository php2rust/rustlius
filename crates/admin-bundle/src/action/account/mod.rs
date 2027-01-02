//! `sylius/sylius src/Sylius/Bundle/AdminBundle/Action/Account`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Action/Account

pub mod render_request_password_reset_page_action;
pub mod render_reset_password_page_action;
pub mod request_password_reset_action;
pub mod reset_password_action;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    render_request_password_reset_page_action::declare();
    render_reset_password_page_action::declare();
    request_password_reset_action::declare();
    reset_password_action::declare();
}
