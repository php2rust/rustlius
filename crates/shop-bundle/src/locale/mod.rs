//! `sylius/sylius src/Sylius/Bundle/ShopBundle/Locale`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Locale

pub mod storage_based_locale_switcher;
pub mod url_based_locale_switcher;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    storage_based_locale_switcher::declare();
    url_based_locale_switcher::declare();
}
