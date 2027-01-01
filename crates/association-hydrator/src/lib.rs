//! Port of sylius-labs/association-hydrator: loads the associations of many
//! entities with one query, in place of one query for each entity.
//!
//! Upstream: sylius-labs/association-hydrator src

pub mod association_hydrator;

/// Registers the classes.
pub fn declare() {
    association_hydrator::declare();
}
