//! `sylius/sylius src/Sylius/Bundle/UserBundle/Reloader`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UserBundle/Reloader

pub mod user_reloader;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    user_reloader::declare();
}
