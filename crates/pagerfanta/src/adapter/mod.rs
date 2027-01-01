//! `pagerfanta/pagerfanta lib/Core/Adapter`.
//!
//! Upstream: pagerfanta/pagerfanta lib/Core/Adapter

pub mod array_adapter;
pub mod callback_adapter;
pub mod concatenation_adapter;
pub mod empty_adapter;
pub mod fixed_adapter;
pub mod null_adapter;
pub mod transforming_adapter;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    array_adapter::declare();
    callback_adapter::declare();
    concatenation_adapter::declare();
    empty_adapter::declare();
    fixed_adapter::declare();
    null_adapter::declare();
    transforming_adapter::declare();
}
