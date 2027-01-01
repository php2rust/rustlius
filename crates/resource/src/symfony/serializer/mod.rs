//! `sylius/resource/Symfony/Serializer`.
//!
//! Upstream: sylius/resource/Symfony/Serializer

pub mod state;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    state::declare();
}
