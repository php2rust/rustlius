//! `knplabs/knp-menu src/Knp/Menu/Loader`.
//!
//! Upstream: knplabs/knp-menu src/Knp/Menu/Loader

pub mod array_loader;
pub mod node_loader;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    array_loader::declare();
    node_loader::declare();
}
