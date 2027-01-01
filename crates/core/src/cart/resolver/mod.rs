//! `sylius/sylius src/Sylius/Component/Core/Cart/Resolver`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Cart/Resolver

pub mod created_by_guest_flag_resolver;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    created_by_guest_flag_resolver::declare();
}
