//! `sylius/sylius src/Sylius/Component/Core/Formatter`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Formatter

pub mod string_inflector;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    string_inflector::declare();
}
