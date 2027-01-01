//! `sylius/twig-hooks src/Hook/Normalizer/Prefix`.
//!
//! Upstream: sylius/twig-hooks src/Hook/Normalizer/Prefix

pub mod composite_prefix_normalizer;
pub mod remove_section_part_normalizer;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    composite_prefix_normalizer::declare();
    remove_section_part_normalizer::declare();
}
