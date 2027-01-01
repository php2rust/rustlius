//! `sylius/theme-bundle src/Factory`.
//!
//! Upstream: sylius/theme-bundle src/Factory

pub mod finder_factory;
pub mod theme_author_factory;
pub mod theme_factory;
pub mod theme_screenshot_factory;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    finder_factory::declare();
    theme_author_factory::declare();
    theme_factory::declare();
    theme_screenshot_factory::declare();
}
