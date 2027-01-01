//! `sylius/sylius src/Sylius/Component/Product/Exception`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Product/Exception

pub mod product_without_options_exception;
pub mod product_without_options_values_exception;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    product_without_options_exception::declare();
    product_without_options_values_exception::declare();
}
