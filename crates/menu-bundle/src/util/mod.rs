//! `knplabs/knp-menu src/Knp/Menu/Util`.
//!
//! Upstream: knplabs/knp-menu src/Knp/Menu/Util

pub mod menu_manipulator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    menu_manipulator::declare();
}
