//! `sylius/sylius src/Sylius/Bundle/OrderBundle/Remover`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/OrderBundle/Remover

pub mod expired_carts_remover;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    expired_carts_remover::declare();
}
