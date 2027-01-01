//! `sylius/grid-bundle src/Bundle/Builder/ActionGroup`.
//!
//! Upstream: sylius/grid-bundle src/Bundle/Builder/ActionGroup

#[expect(
    clippy::module_inception,
    reason = "the class has the name of its namespace"
)]
pub mod action_group;
pub mod bulk_action_group;
pub mod item_action_group;
pub mod main_action_group;
pub mod sub_item_action_group;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    action_group::declare();
    bulk_action_group::declare();
    item_action_group::declare();
    main_action_group::declare();
    sub_item_action_group::declare();
}
