//! `pagerfanta/pagerfanta lib/Core/View/Template`.
//!
//! Upstream: pagerfanta/pagerfanta lib/Core/View/Template

pub mod default_template;
pub mod foundation6_template;
pub mod semantic_ui_template;
#[expect(
    clippy::module_inception,
    reason = "the class has the name of its namespace"
)]
pub mod template;
pub mod twitter_bootstrap3_template;
pub mod twitter_bootstrap4_template;
pub mod twitter_bootstrap5_template;
pub mod twitter_bootstrap_template;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    template::declare();
    default_template::declare();
    foundation6_template::declare();
    semantic_ui_template::declare();
    twitter_bootstrap_template::declare();
    twitter_bootstrap3_template::declare();
    twitter_bootstrap4_template::declare();
    twitter_bootstrap5_template::declare();
}
