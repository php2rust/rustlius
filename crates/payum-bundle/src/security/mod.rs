//! `payum/payum-bundle/Security`.
//!
//! Upstream: payum/payum-bundle/Security

pub mod http_request_verifier;
pub mod token_factory;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    http_request_verifier::declare();
    token_factory::declare();
}
