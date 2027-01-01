//! `sylius/resource/Context/Option`.
//!
//! Upstream: sylius/resource/Context/Option

pub mod metadata_option;
pub mod request_option;
pub mod resource_class_option;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    metadata_option::declare();
    request_option::declare();
    resource_class_option::declare();
}
