//! `knplabs/knp-menu src/Knp/Menu/Integration`.
//!
//! Upstream: knplabs/knp-menu src/Knp/Menu/Integration

pub mod symfony;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    symfony::declare();
}
