//! `sylius/resource/Doctrine`.
//!
//! Upstream: sylius/resource/Doctrine

pub mod common;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    common::declare();
}
