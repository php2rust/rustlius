//! `sylius/mailer-bundle src/Bundle/Sender`.
//!
//! Upstream: sylius/mailer-bundle src/Bundle/Sender

pub mod adapter;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    adapter::declare();
}
