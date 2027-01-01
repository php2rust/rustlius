//! `sylius/mailer src/Component/Sender/Adapter`.
//!
//! Upstream: sylius/mailer src/Component/Sender/Adapter

pub mod abstract_adapter;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    abstract_adapter::declare();
}
