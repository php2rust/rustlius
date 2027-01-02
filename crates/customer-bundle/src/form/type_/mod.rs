//! `sylius/sylius src/Sylius/Bundle/CustomerBundle/Form/Type`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CustomerBundle/Form/Type

pub mod customer_choice_type;
pub mod customer_group_choice_type;
pub mod customer_group_code_choice_type;
pub mod customer_group_type;
pub mod customer_profile_type;
pub mod customer_type;
pub mod gender_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    customer_choice_type::declare();
    customer_group_choice_type::declare();
    customer_group_code_choice_type::declare();
    customer_group_type::declare();
    customer_profile_type::declare();
    customer_type::declare();
    gender_type::declare();
}
