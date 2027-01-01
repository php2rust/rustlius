//! `sylius/resource/Grid`.
//!
//! Upstream: sylius/resource/Grid

pub mod state;
pub mod view;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    state::declare();
    view::declare();
}
