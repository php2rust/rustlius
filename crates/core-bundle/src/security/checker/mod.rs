//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Security/Checker`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Security/Checker

pub mod email_verification_user_checker;
pub mod verification_aware_enabled_user_checker;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    email_verification_user_checker::declare();
    verification_aware_enabled_user_checker::declare();
}
