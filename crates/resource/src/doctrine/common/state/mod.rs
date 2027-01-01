//! `sylius/resource/Doctrine/Common/State`.
//!
//! Upstream: sylius/resource/Doctrine/Common/State

pub mod persist_processor;
pub mod remove_processor;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    persist_processor::declare();
    remove_processor::declare();
}
