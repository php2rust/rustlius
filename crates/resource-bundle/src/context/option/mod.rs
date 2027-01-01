//! `sylius/resource-bundle src/Bundle/Context/Option`.
//!
//! Upstream: sylius/resource-bundle src/Bundle/Context/Option

pub mod request_configuration_option;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    request_configuration_option::declare();
}
