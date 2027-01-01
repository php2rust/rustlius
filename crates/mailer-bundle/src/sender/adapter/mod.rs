//! `sylius/mailer-bundle src/Bundle/Sender/Adapter`.
//!
//! Upstream: sylius/mailer-bundle src/Bundle/Sender/Adapter

pub mod default_adapter;
pub mod symfony_mailer_adapter;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    default_adapter::declare();
    symfony_mailer_adapter::declare();
}
