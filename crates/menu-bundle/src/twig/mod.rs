//! `knplabs/knp-menu src/Knp/Menu/Twig`.
//!
//! Upstream: knplabs/knp-menu src/Knp/Menu/Twig

pub mod helper;
pub mod menu_extension;
pub mod menu_runtime_extension;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    helper::declare();
    menu_extension::declare();
    menu_runtime_extension::declare();
}
