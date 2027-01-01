//! `sylius/mailer src/Component/Event`.
//!
//! Upstream: sylius/mailer src/Component/Event

pub mod email_render_event;
pub mod email_send_event;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    email_render_event::declare();
    email_send_event::declare();
}
