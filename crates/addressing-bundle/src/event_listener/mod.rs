//! `sylius/sylius src/Sylius/Bundle/AddressingBundle/EventListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AddressingBundle/EventListener

pub mod zone_member_integrity_listener;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    zone_member_integrity_listener::declare();
}
