//! `sylius/sylius src/Sylius/Bundle/AdminBundle/Doctrine/Query`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Doctrine/Query

pub mod taxon;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    taxon::declare();
}
