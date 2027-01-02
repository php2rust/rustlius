//! `sylius/sylius src/Sylius/Bundle/PayumBundle/Form/Extension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/Form/Extension

pub mod crypted_gateway_config_type_extension;
pub mod payum_gateway_config_type_extension;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    crypted_gateway_config_type_extension::declare();
    payum_gateway_config_type_extension::declare();
}
