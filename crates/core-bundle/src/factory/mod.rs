//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Factory`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Factory

pub mod order_factory;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    order_factory::declare();
}
