//! `sylius/sylius src/Sylius/Bundle/CoreBundle/OrderPay/Handler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/OrderPay/Handler

pub mod payment_state_flash_handler;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    payment_state_flash_handler::declare();
}
