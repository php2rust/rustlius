//! `sylius/mailer src/Component/Renderer/Adapter`.
//!
//! Upstream: sylius/mailer src/Component/Renderer/Adapter

pub mod abstract_adapter;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    abstract_adapter::declare();
}
