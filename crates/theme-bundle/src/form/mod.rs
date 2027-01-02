//! `sylius/theme-bundle src/Form`.
//!
//! Upstream: sylius/theme-bundle src/Form

pub mod type_;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    type_::declare();
}
