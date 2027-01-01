//! `sylius/sylius src/Sylius/Bundle/UiBundle/Twig`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UiBundle/Twig

pub mod component;
pub mod error_renderer;
pub mod error_template_finder;
pub mod merge_recursive_extension;
pub mod percentage_extension;
pub mod redirect_path_extension;
pub mod ux;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    component::declare();
    error_renderer::declare();
    error_template_finder::declare();
    merge_recursive_extension::declare();
    percentage_extension::declare();
    redirect_path_extension::declare();
    ux::declare();
}
