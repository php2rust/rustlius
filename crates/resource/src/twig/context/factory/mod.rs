//! `sylius/resource/Twig/Context/Factory`.
//!
//! Upstream: sylius/resource/Twig/Context/Factory

pub mod context_factory;
pub mod default_context_factory;
pub mod request_context_factory;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    context_factory::declare();
    default_context_factory::declare();
    request_context_factory::declare();
}
