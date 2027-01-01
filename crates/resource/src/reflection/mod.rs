//! `sylius/resource/Reflection`.
//!
//! Upstream: sylius/resource/Reflection

pub mod callable_reflection;
pub mod class_info;
pub mod class_reflection;
pub mod filter;
pub mod reflection_class_recursive_iterator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    callable_reflection::declare();
    class_reflection::declare();
    filter::declare();
    reflection_class_recursive_iterator::declare();
}
