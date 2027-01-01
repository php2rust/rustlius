//! `sylius/sylius src/Sylius/Component/Core/Context`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Context

pub mod shopper_context;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    shopper_context::declare();
}
