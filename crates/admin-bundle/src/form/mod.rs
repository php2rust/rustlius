//! `sylius/sylius src/Sylius/Bundle/AdminBundle/Form`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Form

pub mod model;

/// Registers the classes.
pub(crate) fn declare() {
    model::declare();
}
