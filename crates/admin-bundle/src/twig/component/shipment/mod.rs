//! `sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/Component/Shipment`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/Component/Shipment

pub mod ship_form_component;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    ship_form_component::declare();
}
