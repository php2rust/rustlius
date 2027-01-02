//! `sylius/sylius src/Sylius/Bundle/LocaleBundle/Form/Type`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/LocaleBundle/Form/Type

pub mod locale_choice_type;
pub mod locale_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    locale_choice_type::declare();
    locale_type::declare();
}
