//! `sylius/sylius src/Sylius/Bundle/ShopBundle/Router`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Router

pub mod locale_stripping_router;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    locale_stripping_router::declare();
}
