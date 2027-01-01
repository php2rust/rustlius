//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Command/Account`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Command/Account

pub mod resend_verification_email;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    resend_verification_email::declare();
}
