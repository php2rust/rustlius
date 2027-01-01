//! `sylius/twig-hooks src/Hook/Normalizer/Name`.
//!
//! Upstream: sylius/twig-hooks src/Hook/Normalizer/Name

pub mod composite_name_normalizer;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    composite_name_normalizer::declare();
}
