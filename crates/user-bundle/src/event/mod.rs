//! `sylius/sylius src/Sylius/Bundle/UserBundle/Event`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UserBundle/Event

pub mod user_event;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    user_event::declare();
}
