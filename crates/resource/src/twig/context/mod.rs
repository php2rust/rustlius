//! `sylius/resource/Twig/Context`.
//!
//! Upstream: sylius/resource/Twig/Context

pub mod factory;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    factory::declare();
}
