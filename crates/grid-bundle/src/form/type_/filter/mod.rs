//! `sylius/grid-bundle src/Bundle/Form/Type/Filter`.
//!
//! Upstream: sylius/grid-bundle src/Bundle/Form/Type/Filter

pub mod boolean_filter_type;
pub mod date_filter_type;
pub mod entity_filter_type;
pub mod enum_filter_type;
pub mod exists_filter_type;
pub mod money_filter_type;
pub mod numeric_range_filter_type;
pub mod select_filter_type;
pub mod string_filter_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    boolean_filter_type::declare();
    date_filter_type::declare();
    entity_filter_type::declare();
    enum_filter_type::declare();
    exists_filter_type::declare();
    money_filter_type::declare();
    numeric_range_filter_type::declare();
    select_filter_type::declare();
    string_filter_type::declare();
}
