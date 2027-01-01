//! `sylius/sylius src/Sylius/Component/Taxonomy/Exception`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Taxonomy/Exception

pub mod taxon_not_found_exception;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    taxon_not_found_exception::declare();
}
