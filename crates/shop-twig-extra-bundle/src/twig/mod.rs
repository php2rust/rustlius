//! `sylius/twig-extra src/Twig`.
//!
//! Upstream: sylius/twig-extra src/Twig

pub mod extension;
pub mod ux;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    extension::declare();
    ux::declare();
}
