//! `sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/Component/Customer`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/Component/Customer

pub mod order_statistics_component;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    order_statistics_component::declare();
}
