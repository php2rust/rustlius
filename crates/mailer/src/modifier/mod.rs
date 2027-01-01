//! `sylius/mailer src/Component/Modifier`.
//!
//! Upstream: sylius/mailer src/Component/Modifier

pub mod composite_email_modifier;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    composite_email_modifier::declare();
}
