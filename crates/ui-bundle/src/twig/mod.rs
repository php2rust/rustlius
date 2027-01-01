//! `sylius/sylius src/Sylius/Bundle/UiBundle/Twig`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UiBundle/Twig

pub mod merge_recursive_extension;
pub mod percentage_extension;
pub mod redirect_path_extension;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    merge_recursive_extension::declare();
    percentage_extension::declare();
    redirect_path_extension::declare();
}
