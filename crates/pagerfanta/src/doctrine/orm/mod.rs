//! The adapters for the ORM.
//!
//! Upstream: pagerfanta/pagerfanta lib/Adapter/Doctrine/ORM

pub mod query_adapter;

/// Registers the classes.
pub(crate) fn declare() {
    query_adapter::declare();
}
