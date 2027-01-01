//! `sylius/sylius src/Sylius/Bundle/CoreBundle/CommandHandler/Account`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CommandHandler/Account

pub mod resend_verification_email_handler;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    resend_verification_email_handler::declare();
}
