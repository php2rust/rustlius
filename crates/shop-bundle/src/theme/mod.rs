//! `sylius/sylius src/Sylius/Bundle/ShopBundle/Theme`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Theme

pub mod channel_based_theme_context;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    channel_based_theme_context::declare();
}
