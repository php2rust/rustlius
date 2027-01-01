//! `sylius/sylius src/Sylius/Component/Promotion/Exception`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Promotion/Exception

pub mod catalog_promotion_not_found_exception;
pub mod failed_generation_exception;
pub mod invalid_catalog_promotion_state_exception;
pub mod unsupported_type_exception;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    catalog_promotion_not_found_exception::declare();
    failed_generation_exception::declare();
    invalid_catalog_promotion_state_exception::declare();
    unsupported_type_exception::declare();
}
