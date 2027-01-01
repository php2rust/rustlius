//! `sylius/twig-hooks src/Twig/Runtime`.
//!
//! Upstream: sylius/twig-hooks src/Twig/Runtime

pub mod hooks_runtime;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    hooks_runtime::declare();
}
