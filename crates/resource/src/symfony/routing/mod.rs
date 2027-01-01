//! `sylius/resource/Symfony/Routing`.
//!
//! Upstream: sylius/resource/Symfony/Routing

pub mod factory;
pub mod loader;
pub mod redirect_handler;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    factory::declare();
    loader::declare();
    redirect_handler::declare();
}
