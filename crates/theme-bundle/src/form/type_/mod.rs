//! `sylius/theme-bundle src/Form/Type`.
//!
//! Upstream: sylius/theme-bundle src/Form/Type

pub mod theme_choice_type;
pub mod theme_name_choice_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    theme_choice_type::declare();
    theme_name_choice_type::declare();
}
