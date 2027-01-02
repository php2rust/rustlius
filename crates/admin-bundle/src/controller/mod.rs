//! `sylius/sylius src/Sylius/Bundle/AdminBundle/Controller`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Controller

pub mod redirect_handler;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    redirect_handler::declare();
}
