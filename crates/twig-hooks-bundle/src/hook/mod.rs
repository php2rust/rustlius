//! `sylius/twig-hooks src/Hook`.
//!
//! Upstream: sylius/twig-hooks src/Hook

pub mod metadata;
pub mod normalizer;
pub mod renderer;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    metadata::declare();
    normalizer::declare();
    renderer::declare();
}
