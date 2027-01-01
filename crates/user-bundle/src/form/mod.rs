//! `sylius/sylius src/Sylius/Bundle/UserBundle/Form`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UserBundle/Form

pub mod model;

/// Registers the classes.
pub(crate) fn declare() {
    model::declare();
}
