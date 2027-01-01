//! `sylius/sylius src/Sylius/Bundle/UserBundle/Mailer`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UserBundle/Mailer

pub mod emails;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    emails::declare();
}
