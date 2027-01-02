//! The grids of the shop: lists with filters, sorting and actions.
//!
//! Upstream: sylius/grid src/Component

pub mod attribute;
pub mod builder;
pub mod configuration;
pub mod data;
pub mod data_extractor;
pub mod definition;
pub mod event;
pub mod exception;
pub mod field_types;
pub mod filter;
pub mod filtering;
pub mod mutator;
pub mod parameters;
pub mod provider;
pub mod sorting;
pub mod validation;
pub mod view;

/// Registers the classes of the package.
pub fn declare() {
    view::declare();
    validation::declare();
    sorting::declare();
    provider::declare();
    parameters::declare();
    mutator::declare();
    filtering::declare();
    filter::declare();
    field_types::declare();
    exception::declare();
    event::declare();
    definition::declare();
    data_extractor::declare();
    data::declare();
    configuration::declare();
    builder::declare();
    attribute::declare();
}
