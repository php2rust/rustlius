//! `sylius/resource-bundle src/Bundle/Form/EventSubscriber`.
//!
//! Upstream: sylius/resource-bundle src/Bundle/Form/EventSubscriber

pub mod add_code_form_subscriber;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    add_code_form_subscriber::declare();
}
