//! `sylius/sylius src/Sylius/Bundle/AddressingBundle/Validator/Constraints`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AddressingBundle/Validator/Constraints

pub mod province_address_constraint;
pub mod province_address_constraint_validator;
pub mod unique_province_collection;
pub mod unique_province_collection_validator;
pub mod zone_cannot_contain_itself;
pub mod zone_cannot_contain_itself_validator;
pub mod zone_member_group;
pub mod zone_member_group_validator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    province_address_constraint::declare();
    province_address_constraint_validator::declare();
    unique_province_collection::declare();
    unique_province_collection_validator::declare();
    zone_cannot_contain_itself::declare();
    zone_cannot_contain_itself_validator::declare();
    zone_member_group::declare();
    zone_member_group_validator::declare();
}
