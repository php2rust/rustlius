//! `sylius/twig-hooks src/Hookable/Checker`.
//!
//! Upstream: sylius/twig-hooks src/Hookable/Checker

pub mod hookable_condition_checker;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    hookable_condition_checker::declare();
}
