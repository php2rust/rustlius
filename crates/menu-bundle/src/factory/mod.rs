//! `knplabs/knp-menu src/Knp/Menu/Factory`.
//!
//! Upstream: knplabs/knp-menu src/Knp/Menu/Factory

pub mod core_extension;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    core_extension::declare();
}
