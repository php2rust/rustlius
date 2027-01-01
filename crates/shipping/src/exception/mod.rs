//! `sylius/sylius src/Sylius/Component/Shipping/Exception`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Shipping/Exception

pub mod unresolved_default_shipping_method_exception;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    unresolved_default_shipping_method_exception::declare();
}
