//! `sylius/sylius src/Sylius/Bundle/AdminBundle/Form/EventSubscriber`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Form/EventSubscriber

pub mod add_user_form_subscriber;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    add_user_form_subscriber::declare();
}
