//! `sylius/twig-hooks src/Hookable`.
//!
//! Upstream: sylius/twig-hooks src/Hookable

pub mod abstract_hookable;
pub mod checker;
pub mod disabled_hookable;
pub mod hookable_component;
pub mod hookable_template;
pub mod merger;
pub mod metadata;
pub mod renderer;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    abstract_hookable::declare();
    checker::declare();
    disabled_hookable::declare();
    hookable_component::declare();
    hookable_template::declare();
    merger::declare();
    metadata::declare();
    renderer::declare();
}
