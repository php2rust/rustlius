//! `sylius/resource/Humanizer`.
//!
//! Upstream: sylius/resource/Humanizer

pub mod string_humanizer;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    string_humanizer::declare();
}
