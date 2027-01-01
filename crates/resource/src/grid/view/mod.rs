//! `sylius/resource/Grid/View`.
//!
//! Upstream: sylius/resource/Grid/View

pub mod factory;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    factory::declare();
}
