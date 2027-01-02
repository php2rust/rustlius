//! `sylius/sylius src/Sylius/Bundle/UiBundle/Menu`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UiBundle/Menu

pub mod event;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    event::declare();
}
