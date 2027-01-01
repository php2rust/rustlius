//! `knplabs/knp-menu src/Knp/Menu/Twig`.
//!
//! Upstream: knplabs/knp-menu src/Knp/Menu/Twig

pub mod menu_extension;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    menu_extension::declare();
}
