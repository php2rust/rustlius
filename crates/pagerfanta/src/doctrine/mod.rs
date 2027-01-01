//! The adapters for Doctrine.
//!
//! Upstream: pagerfanta/pagerfanta lib/Adapter/Doctrine

pub mod orm;

/// Registers the classes.
pub(crate) fn declare() {
    orm::declare();
}
