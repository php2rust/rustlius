//! Port of sylius/api-bundle: the HTTP API of the shop.
//!
//! Upstream: sylius/api-bundle

mod api_loader;
pub mod applicator;
pub mod assigner;
pub mod changer;
pub mod checker;
pub mod command;
pub mod command_handler;
mod configuration;
pub mod context;
pub mod creator;
pub mod event;
pub mod event_handler;
pub mod event_listener;
pub mod event_subscriber;
pub mod exception;
pub mod mapper;
pub mod modifier;
pub mod provider;
pub mod query;
pub mod query_handler;
pub mod resolver;
pub mod section_resolver;
pub mod security;
pub mod validator;

use include_dir::{Dir, include_dir};
use package_bundle::autoconfiguration::{TagValue, tag_attribute};
use package_bundle::{Package, Services};
use php2rs_compatibility_tools::value::{PhpArray, php_array};
use symfony_config::definition::builder::TreeBuilder;
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::class_metadata::ClassRegistry;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::exception::Result;

/// Gives the classes of the services their constructors.
pub fn register_classes(classes: &mut ClassRegistry) {
    api_loader::register_classes(classes);
}

/// The bundle of sylius/api-bundle.
#[derive(Debug)]
pub struct SyliusApiBundle;

static FILES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/bundle");

impl Package for SyliusApiBundle {
    const CLASS: &'static str = "Sylius\\Bundle\\ApiBundle\\SyliusApiBundle";
    const EXTENSION: &'static str =
        "Sylius\\Bundle\\ApiBundle\\DependencyInjection\\SyliusApiExtension";
    const PATH: &'static str = "sylius/sylius/src/Sylius/Bundle/ApiBundle";
    const FILES: &'static Dir<'static> = &FILES;

    fn declare() {
        validator::declare();
        security::declare();
        section_resolver::declare();
        resolver::declare();
        query_handler::declare();
        query::declare();
        provider::declare();
        modifier::declare();
        mapper::declare();
        exception::declare();
        event_subscriber::declare();
        event_listener::declare();
        event_handler::declare();
        event::declare();
        creator::declare();
        context::declare();
        command_handler::declare();
        command::declare();
        checker::declare();
        changer::declare();
        assigner::declare();
        applicator::declare();
    }

    fn configuration() -> std::result::Result<TreeBuilder, symfony_config::Error> {
        configuration::tree()
    }

    fn load(config: &PhpArray, services: &Services<'_>) -> Result<()> {
        for name in [
            "enabled",
            "default_image_filter",
            "eager_loading.force_eager",
            "filter_eager_loading_extension.restricted_resources",
            "order_states_to_filter_out",
            "operations_to_remove",
            "jwt.firewall_expectations",
            "shop_payment_request.allowed_actions",
        ] {
            let value = match name.split_once('.') {
                Some((section, name)) => config::at(config::get(config, section), name),
                None => config::get(config, name),
            };
            services
                .container()
                .set_parameter(&format!("sylius_api.{name}"), value.clone())?;
        }
        services.load("services")?;
        // API Platform sets this parameter when its documentation is on.
        let swagger = services
            .container()
            .has_parameter("api_platform.swagger.api_keys");
        if swagger {
            services.load("integrations/swagger")?;
        }
        autoconfigure(&mut services.container());
        Ok(())
    }

    fn prepend(services: &Services<'_>) -> Option<Result<()>> {
        let path = format!("{}/Resources/config/api_platform", Self::directory());
        services.container().prepend_extension_config(
            "api_platform",
            php_array!["mapping" => php_array!["paths" => php_array![path]]],
        );
        Some(Ok(()))
    }
}

/// The tag of each attribute of a service.
fn autoconfigure(container: &mut ContainerBuilder) {
    for (attribute, tag) in [
        (
            "Sylius\\Bundle\\ApiBundle\\Attribute\\AsDocumentationModifier",
            "sylius.open_api.modifier",
        ),
        (
            "Sylius\\Bundle\\ApiBundle\\Attribute\\AsPaymentConfigurationProvider",
            "sylius.api.payment_method_handler",
        ),
    ] {
        let priority = TagValue::new("priority", 0, 0);
        tag_attribute(container, attribute, tag, vec![priority]);
    }
}
