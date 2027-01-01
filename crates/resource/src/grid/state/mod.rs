//! `sylius/resource/Grid/State`.
//!
//! Upstream: sylius/resource/Grid/State

pub mod request_grid_provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    request_grid_provider::declare();
}
