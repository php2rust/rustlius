//! `sylius/sylius src/Sylius/Bundle/AdminBundle/Menu/Provider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Menu/Provider

pub mod main;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    main::declare();
}
