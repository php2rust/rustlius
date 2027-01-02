//! `sylius/sylius src/Sylius/Bundle/PayumBundle/Exception`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/Exception

pub mod non_existing_payum_token_exception;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    non_existing_payum_token_exception::declare();
}
