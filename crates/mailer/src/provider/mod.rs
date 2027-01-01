//! `sylius/mailer src/Component/Provider`.
//!
//! Upstream: sylius/mailer src/Component/Provider

pub mod default_settings_provider;
pub mod email_provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    default_settings_provider::declare();
    email_provider::declare();
}
