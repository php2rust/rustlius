//! `sylius/twig-hooks src/Twig`.
//!
//! Upstream: sylius/twig-hooks src/Twig

pub mod component;
pub mod exception;
pub mod hooks_extension;
pub mod runtime;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    component::declare();
    exception::declare();
    runtime::declare();
}
