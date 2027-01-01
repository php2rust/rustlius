//! `sylius/grid-bundle src/Bundle/Builder/Action`.
//!
//! Upstream: sylius/grid-bundle src/Bundle/Builder/Action

#[expect(
    clippy::module_inception,
    reason = "the class has the name of its namespace"
)]
pub mod action;
pub mod apply_transition_action;
pub mod create_action;
pub mod delete_action;
pub mod show_action;
pub mod update_action;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    action::declare();
    apply_transition_action::declare();
    create_action::declare();
    delete_action::declare();
    show_action::declare();
    update_action::declare();
}
