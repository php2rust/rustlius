//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Security`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Security

pub mod checker;
pub mod impersonation_voter;
pub mod user_impersonator;
pub mod user_password_resetter;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    checker::declare();
    impersonation_voter::declare();
    user_impersonator::declare();
    user_password_resetter::declare();
}
