//! `sylius/resource/Metadata`.
//!
//! Upstream: sylius/resource/Metadata

pub mod dash_path_segment_name_generator;
pub mod http_operation_initiator;
#[expect(
    clippy::module_inception,
    reason = "the class has the name of its namespace"
)]
pub mod operation;
pub mod underscore_path_segment_name_generator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    dash_path_segment_name_generator::declare();
    http_operation_initiator::declare();
    operation::declare();
    underscore_path_segment_name_generator::declare();
}
