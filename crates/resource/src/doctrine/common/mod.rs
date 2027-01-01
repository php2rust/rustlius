//! `sylius/resource/Doctrine/Common`.
//!
//! Upstream: sylius/resource/Doctrine/Common

pub mod metadata;
pub mod state;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    metadata::declare();
    state::declare();
}
