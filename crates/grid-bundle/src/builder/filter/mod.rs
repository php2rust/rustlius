//! `sylius/grid-bundle src/Bundle/Builder/Filter`.
//!
//! Upstream: sylius/grid-bundle src/Bundle/Builder/Filter

pub mod boolean_filter;
pub mod date_filter;
pub mod entity_filter;
pub mod enum_filter;
pub mod exists_filter;
#[expect(
    clippy::module_inception,
    reason = "the class has the name of its namespace"
)]
pub mod filter;
pub mod money_filter;
pub mod select_filter;
pub mod string_filter;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    boolean_filter::declare();
    date_filter::declare();
    entity_filter::declare();
    enum_filter::declare();
    exists_filter::declare();
    filter::declare();
    money_filter::declare();
    select_filter::declare();
    string_filter::declare();
}
