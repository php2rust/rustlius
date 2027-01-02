//! `sylius/resource-bundle src/Bundle/Controller`.
//!
//! Upstream: sylius/resource-bundle src/Bundle/Controller

pub mod bc_layer_request;
pub mod container_aware;
#[expect(
    clippy::module_inception,
    reason = "the class has the name of its namespace"
)]
pub mod controller;
pub mod disabled_authorization_checker;
pub mod event_dispatcher;
pub mod flash_helper;
pub mod new_resource_factory;
pub mod parameters;
pub mod parameters_parser;
pub mod redirect_handler;
pub mod request_configuration;
pub mod request_configuration_factory;
pub mod resource_controller;
pub mod resource_delete_handler;
pub mod resource_form_factory;
pub mod resource_update_handler;
pub mod resources_collection_provider;
pub mod resources_resolver;
pub mod single_resource_provider;
pub mod state_machine;
pub mod view_handler;
pub mod workflow;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    disabled_authorization_checker::declare();
    event_dispatcher::declare();
    flash_helper::declare();
    new_resource_factory::declare();
    parameters::declare();
    parameters_parser::declare();
    redirect_handler::declare();
    request_configuration::declare();
    request_configuration_factory::declare();
    resource_controller::declare();
    resource_delete_handler::declare();
    resource_form_factory::declare();
    resource_update_handler::declare();
    resources_collection_provider::declare();
    resources_resolver::declare();
    single_resource_provider::declare();
    state_machine::declare();
    view_handler::declare();
    workflow::declare();
}
