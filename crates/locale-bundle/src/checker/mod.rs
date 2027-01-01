//! `sylius/sylius src/Sylius/Bundle/LocaleBundle/Checker`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/LocaleBundle/Checker

pub mod locale_usage_checker;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    locale_usage_checker::declare();
}
