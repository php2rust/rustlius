//! `sylius/sylius src/Sylius/Component/Payment/Encryption/Exception`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Payment/Encryption/Exception

pub mod encryption_exception;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    encryption_exception::declare();
}
