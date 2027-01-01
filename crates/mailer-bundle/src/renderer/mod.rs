//! `sylius/mailer-bundle src/Bundle/Renderer`.
//!
//! Upstream: sylius/mailer-bundle src/Bundle/Renderer

pub mod adapter;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    adapter::declare();
}
