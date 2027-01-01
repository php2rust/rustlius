//! `sylius/resource/Metadata/Resource/Factory`.
//!
//! Upstream: sylius/resource/Metadata/Resource/Factory

pub mod attributes_resource_class_list_factory;
pub mod attributes_resource_metadata_collection_factory;
pub mod cached_resource_class_list_factory;
pub mod cached_resource_metadata_collection_factory;
pub mod event_short_name_resource_metadata_collection_factory;
pub mod factory_resource_metadata_collection_factory;
pub mod mutator_resource_metadata_collection_factory;
pub mod operation_defaults;
pub mod php_file_resource_class_list_factory;
pub mod php_file_resource_metadata_collection_factory;
pub mod plural_name_resource_metadata_collection_factory;
pub mod provider_resource_metadata_collection_factory;
pub mod redirect_resource_metadata_collection_factory;
pub mod state_machine_resource_metadata_collection_factory;
pub mod templates_dir_resource_metadata_collection_factory;
pub mod vars_resource_metadata_collection_factory;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    attributes_resource_class_list_factory::declare();
    attributes_resource_metadata_collection_factory::declare();
    cached_resource_class_list_factory::declare();
    cached_resource_metadata_collection_factory::declare();
    event_short_name_resource_metadata_collection_factory::declare();
    factory_resource_metadata_collection_factory::declare();
    mutator_resource_metadata_collection_factory::declare();
    php_file_resource_class_list_factory::declare();
    php_file_resource_metadata_collection_factory::declare();
    plural_name_resource_metadata_collection_factory::declare();
    provider_resource_metadata_collection_factory::declare();
    redirect_resource_metadata_collection_factory::declare();
    state_machine_resource_metadata_collection_factory::declare();
    templates_dir_resource_metadata_collection_factory::declare();
    vars_resource_metadata_collection_factory::declare();
}
