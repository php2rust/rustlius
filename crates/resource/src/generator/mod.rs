//! `sylius/resource/Generator`.
//!
//! Upstream: sylius/resource/Generator

pub mod randomness_generator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    randomness_generator::declare();
}
