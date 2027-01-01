//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Assigner`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Assigner

pub mod customer_ip_assigner;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    customer_ip_assigner::declare();
}
