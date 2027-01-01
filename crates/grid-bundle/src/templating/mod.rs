//! `sylius/grid-bundle src/Bundle/Templating`.
//!
//! Upstream: sylius/grid-bundle src/Bundle/Templating

pub mod helper;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    helper::declare();
}
