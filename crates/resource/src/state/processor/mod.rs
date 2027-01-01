//! `sylius/resource/State`.
//!
//! Upstream: sylius/resource/State

pub mod bulk_aware_processor;
pub mod event_dispatcher_bulk_aware_processor;
pub mod flash_processor;
#[expect(
    clippy::module_inception,
    reason = "the class has the name of its namespace"
)]
pub mod processor;
pub mod respond_processor;
pub mod write_processor;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    bulk_aware_processor::declare();
    event_dispatcher_bulk_aware_processor::declare();
    flash_processor::declare();
    processor::declare();
    respond_processor::declare();
    write_processor::declare();
}
