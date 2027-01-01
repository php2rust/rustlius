//! `sylius/grid-bundle src/Bundle/Storage`.
//!
//! Upstream: sylius/grid-bundle src/Bundle/Storage

pub mod session_filter_storage;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    session_filter_storage::declare();
}
