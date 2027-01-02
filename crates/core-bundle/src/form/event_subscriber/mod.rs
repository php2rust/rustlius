//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Form/EventSubscriber`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/EventSubscriber

pub mod add_base_currency_subscriber;
pub mod channel_form_subscriber;
pub mod customer_registration_form_subscriber;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    add_base_currency_subscriber::declare();
    channel_form_subscriber::declare();
    customer_registration_form_subscriber::declare();
}
