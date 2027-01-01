//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Checkout`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Checkout

pub mod checkout_redirect_listener;
pub mod checkout_resolver;
pub mod checkout_state_url_generator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    checkout_redirect_listener::declare();
    checkout_resolver::declare();
    checkout_state_url_generator::declare();
}
