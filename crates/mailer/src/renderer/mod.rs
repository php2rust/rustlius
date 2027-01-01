//! `sylius/mailer src/Component/Renderer`.
//!
//! Upstream: sylius/mailer src/Component/Renderer

pub mod adapter;
pub mod rendered_email;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    adapter::declare();
    rendered_email::declare();
}
