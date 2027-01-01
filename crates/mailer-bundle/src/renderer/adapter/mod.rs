//! `sylius/mailer-bundle src/Bundle/Renderer/Adapter`.
//!
//! Upstream: sylius/mailer-bundle src/Bundle/Renderer/Adapter

pub mod email_default_adapter;
pub mod email_twig_adapter;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    email_default_adapter::declare();
    email_twig_adapter::declare();
}
