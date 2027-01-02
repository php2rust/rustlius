//! `sylius/sylius src/Sylius/Bundle/AddressingBundle/Form/EventListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AddressingBundle/Form/EventListener

pub mod build_address_form_subscriber;
pub mod build_zone_form_subscriber;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    build_address_form_subscriber::declare();
    build_zone_form_subscriber::declare();
}
