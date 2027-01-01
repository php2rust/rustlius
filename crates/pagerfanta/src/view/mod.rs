//! `pagerfanta/pagerfanta lib/Core/View`.
//!
//! Upstream: pagerfanta/pagerfanta lib/Core/View

pub mod default_view;
pub mod foundation6_view;
pub mod optionable_view;
pub mod semantic_ui_view;
pub mod sequential_view;
pub mod template;
pub mod template_view;
pub mod twitter_bootstrap3_view;
pub mod twitter_bootstrap4_view;
pub mod twitter_bootstrap5_view;
pub mod twitter_bootstrap_view;
#[expect(
    clippy::module_inception,
    reason = "the class has the name of its namespace"
)]
pub mod view;
pub mod view_factory;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    view::declare();
    template_view::declare();
    default_view::declare();
    foundation6_view::declare();
    optionable_view::declare();
    semantic_ui_view::declare();
    sequential_view::declare();
    template::declare();
    twitter_bootstrap_view::declare();
    twitter_bootstrap3_view::declare();
    twitter_bootstrap4_view::declare();
    twitter_bootstrap5_view::declare();
    view_factory::declare();
}
