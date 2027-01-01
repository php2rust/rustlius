//! `sylius/theme-bundle src/Translation/Finder`.
//!
//! Upstream: sylius/theme-bundle src/Translation/Finder

pub mod legacy_translation_files_finder;
pub mod ordering_translation_files_finder;
pub mod translation_files_finder;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    legacy_translation_files_finder::declare();
    ordering_translation_files_finder::declare();
    translation_files_finder::declare();
}
