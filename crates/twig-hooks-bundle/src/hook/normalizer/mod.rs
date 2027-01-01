//! `sylius/twig-hooks src/Hook/Normalizer`.
//!
//! Upstream: sylius/twig-hooks src/Hook/Normalizer

pub mod name;
pub mod prefix;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    name::declare();
    prefix::declare();
}
