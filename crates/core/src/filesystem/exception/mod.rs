//! `sylius/sylius src/Sylius/Component/Core/Filesystem/Exception`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Filesystem/Exception

pub mod file_not_found_exception;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    file_not_found_exception::declare();
}
