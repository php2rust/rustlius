//! `symfony/webpack-encore-bundle src/Twig`.
//!
//! Upstream: symfony/webpack-encore-bundle src/Twig

pub mod entry_files_twig_extension;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    entry_files_twig_extension::declare();
}
