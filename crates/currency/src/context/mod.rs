//! `sylius/sylius src/Sylius/Component/Currency/Context`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Currency/Context

pub mod composite_currency_context;
pub mod currency_not_found_exception;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    composite_currency_context::declare();
    currency_not_found_exception::declare();
}
