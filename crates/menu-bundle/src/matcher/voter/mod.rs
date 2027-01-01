//! `knplabs/knp-menu src/Knp/Menu/Matcher/Voter`.
//!
//! Upstream: knplabs/knp-menu src/Knp/Menu/Matcher/Voter

pub mod callback_voter;
pub mod regex_voter;
pub mod route_voter;
pub mod uri_voter;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    callback_voter::declare();
    regex_voter::declare();
    route_voter::declare();
    uri_voter::declare();
}
