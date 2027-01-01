//! `knplabs/knp-menu src/Knp/Menu/Integration/Symfony`.
//!
//! Upstream: knplabs/knp-menu src/Knp/Menu/Integration/Symfony

pub mod routing_extension;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    routing_extension::declare();
}
