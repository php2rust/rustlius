//! `sylius/mailer src/Component/Sender`.
//!
//! Upstream: sylius/mailer src/Component/Sender

pub mod adapter;
#[expect(
    clippy::module_inception,
    reason = "the class has the name of its namespace"
)]
pub mod sender;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    adapter::declare();
    sender::declare();
}
