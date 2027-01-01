//! `sylius/resource/Symfony/Session/Flash`.
//!
//! Upstream: sylius/resource/Symfony/Session/Flash

pub mod flash_helper;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    flash_helper::declare();
}
