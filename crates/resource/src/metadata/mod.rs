//! `sylius/resource/Metadata`.
//!
//! Upstream: sylius/resource/Metadata

pub mod api;
pub mod apply_state_machine_transition;
pub mod as_operation_mutator;
pub mod as_resource;
pub mod as_resource_mutator;
pub mod bulk_delete;
pub mod bulk_update;
pub mod create;
pub mod delete;
pub mod extractor;
pub mod http_operation;
pub mod index;
pub mod inflector;
pub mod mutator;
pub mod operation;
pub mod operations;
pub mod resource;
pub mod resource_metadata;
pub mod show;
pub mod update;
pub mod util;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    api::declare();
    http_operation::declare();
    apply_state_machine_transition::declare();
    as_operation_mutator::declare();
    as_resource::declare();
    as_resource_mutator::declare();
    bulk_delete::declare();
    bulk_update::declare();
    create::declare();
    delete::declare();
    extractor::declare();
    index::declare();
    inflector::declare();
    mutator::declare();
    operation::declare();
    operations::declare();
    resource::declare();
    resource_metadata::declare();
    show::declare();
    update::declare();
    util::declare();
}
