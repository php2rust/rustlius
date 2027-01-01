//! `sylius/resource/Symfony/Form`.
//!
//! Upstream: sylius/resource/Symfony/Form

pub mod factory;
pub mod state;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    factory::declare();
    state::declare();
}
