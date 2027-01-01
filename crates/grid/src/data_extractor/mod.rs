//! `sylius/grid src/Component/DataExtractor`.
//!
//! Upstream: sylius/grid src/Component/DataExtractor

pub mod property_access_data_extractor;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    property_access_data_extractor::declare();
}
