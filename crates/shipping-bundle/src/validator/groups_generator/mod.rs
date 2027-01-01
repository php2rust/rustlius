//! `sylius/sylius src/Sylius/Bundle/ShippingBundle/Validator/GroupsGenerator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShippingBundle/Validator/GroupsGenerator

pub mod shipping_method_configuration_groups_generator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    shipping_method_configuration_groups_generator::declare();
}
