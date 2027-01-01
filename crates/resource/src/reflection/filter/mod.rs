//! `sylius/resource/Reflection/Filter`.
//!
//! Upstream: sylius/resource/Reflection/Filter

pub mod function_arguments_filter;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    function_arguments_filter::declare();
}
