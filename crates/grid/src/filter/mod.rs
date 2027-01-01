//! `sylius/grid src/Component/Filter`.
//!
//! Upstream: sylius/grid src/Component/Filter

pub mod boolean_filter;
pub mod date_filter;
pub mod entity_filter;
pub mod exists_filter;
pub mod money_filter;
pub mod numeric_range_filter;
pub mod select_filter;
pub mod string_filter;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    boolean_filter::declare();
    date_filter::declare();
    entity_filter::declare();
    exists_filter::declare();
    money_filter::declare();
    numeric_range_filter::declare();
    select_filter::declare();
    string_filter::declare();
}
