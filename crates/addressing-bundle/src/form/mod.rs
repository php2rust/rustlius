//! `sylius/sylius src/Sylius/Bundle/AddressingBundle/Form`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AddressingBundle/Form

pub mod event_listener;
pub mod type_;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    event_listener::declare();
    type_::declare();
}
