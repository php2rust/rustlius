//! `sylius/resource/Symfony/Request`.
//!
//! Upstream: sylius/resource/Symfony/Request

pub mod repository_argument_resolver;
pub mod state;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    repository_argument_resolver::declare();
    state::declare();
}
