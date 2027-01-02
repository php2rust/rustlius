//! `sylius/sylius src/Sylius/Bundle/AddressingBundle/Form/Type`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AddressingBundle/Form/Type

pub mod address_type;
pub mod country_choice_type;
pub mod country_code_choice_type;
pub mod country_type;
pub mod province_choice_type;
pub mod province_code_choice_type;
pub mod province_type;
pub mod zone_choice_type;
pub mod zone_code_choice_type;
pub mod zone_member_type;
pub mod zone_type;
pub mod zone_type_choice_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    address_type::declare();
    country_choice_type::declare();
    country_code_choice_type::declare();
    country_type::declare();
    province_choice_type::declare();
    province_code_choice_type::declare();
    province_type::declare();
    zone_choice_type::declare();
    zone_code_choice_type::declare();
    zone_member_type::declare();
    zone_type::declare();
    zone_type_choice_type::declare();
}
