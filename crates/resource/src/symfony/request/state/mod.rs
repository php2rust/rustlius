//! `sylius/resource/Symfony/Request/State`.
//!
//! Upstream: sylius/resource/Symfony/Request/State

pub mod api_responder;
pub mod provider;
pub mod responder;
pub mod twig_responder;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    api_responder::declare();
    provider::declare();
    responder::declare();
    twig_responder::declare();
}
