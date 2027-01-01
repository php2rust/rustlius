//! `sylius/resource/Symfony/Session`.
//!
//! Upstream: sylius/resource/Symfony/Session

pub mod flash;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    flash::declare();
}
