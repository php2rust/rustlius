//! `sylius/sylius src/Sylius/Component/User/Security/Checker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/User/Security/Checker

pub mod enabled_user_checker;
pub mod token_uniqueness_checker;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    enabled_user_checker::declare();
    token_uniqueness_checker::declare();
}
