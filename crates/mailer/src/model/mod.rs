//! `sylius/mailer src/Component/Model`.
//!
//! Upstream: sylius/mailer src/Component/Model

pub mod email;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    email::declare();
}
