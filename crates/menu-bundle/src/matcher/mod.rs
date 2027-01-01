//! `knplabs/knp-menu src/Knp/Menu/Matcher`.
//!
//! Upstream: knplabs/knp-menu src/Knp/Menu/Matcher

#[expect(
    clippy::module_inception,
    reason = "the class has the name of its namespace"
)]
pub mod matcher;
pub mod voter;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    matcher::declare();
    voter::declare();
}
