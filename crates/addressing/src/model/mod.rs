//! The models.

pub mod address;
pub mod address_log_entry;
pub mod country;
pub mod province;
pub mod zone;
pub mod zone_member;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    address::declare();
    address_log_entry::declare();
    country::declare();
    province::declare();
    zone::declare();
    zone_member::declare();
}
