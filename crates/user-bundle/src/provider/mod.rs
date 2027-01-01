//! `sylius/sylius src/Sylius/Bundle/UserBundle/Provider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UserBundle/Provider

pub mod abstract_user_provider;
pub mod email_provider;
pub mod username_or_email_provider;
pub mod username_provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    abstract_user_provider::declare();
    email_provider::declare();
    username_or_email_provider::declare();
    username_provider::declare();
}
