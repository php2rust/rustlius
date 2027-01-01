//! `sylius/sylius src/Sylius/Component/Core/Promotion/Exception`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Promotion/Exception

pub mod promotion_usage_limit_reached_exception;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    promotion_usage_limit_reached_exception::declare();
}
