//! `sylius/sylius src/Sylius/Bundle/TaxationBundle/Form/Type`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/TaxationBundle/Form/Type

pub mod tax_calculator_choice_type;
pub mod tax_category_choice_type;
pub mod tax_category_type;
pub mod tax_rate_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    tax_calculator_choice_type::declare();
    tax_category_choice_type::declare();
    tax_category_type::declare();
    tax_rate_type::declare();
}
