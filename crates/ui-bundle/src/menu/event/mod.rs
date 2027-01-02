//! `sylius/sylius src/Sylius/Bundle/UiBundle/Menu/Event`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UiBundle/Menu/Event

pub mod menu_builder_event;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    menu_builder_event::declare();
}
