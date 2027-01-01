//! `sylius/mailer src/Component/Factory`.
//!
//! Upstream: sylius/mailer src/Component/Factory

pub mod email_factory;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    email_factory::declare();
}
