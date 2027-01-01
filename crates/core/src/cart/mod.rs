//! `sylius/sylius src/Sylius/Component/Core/Cart`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Cart

pub mod context;
pub mod modifier;
pub mod resolver;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    context::declare();
    modifier::declare();
    resolver::declare();
}
