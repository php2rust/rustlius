//! `sylius/sylius src/Sylius/Bundle/UiBundle/Form/Type`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UiBundle/Form/Type

pub mod security_login_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    security_login_type::declare();
}
