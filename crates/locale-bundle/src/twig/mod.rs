//! `sylius/sylius src/Sylius/Bundle/LocaleBundle/Twig`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/LocaleBundle/Twig

pub mod locale_extension;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    locale_extension::declare();
}
