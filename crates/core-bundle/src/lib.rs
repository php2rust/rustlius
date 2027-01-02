//! Port of sylius/core-bundle: connects the other bundles to one shop.
//!
//! The telemetry of Sylius is not ported: its parameters exist, but no
//! data is sent.
//!
//! Upstream: sylius/core-bundle

pub mod assigner;
mod attributes;
pub mod calculator;
pub mod catalog_promotion;
pub mod checkout;
pub mod command;
pub mod command_dispatcher;
pub mod command_handler;
mod compiler;
mod configuration;
mod constants;
pub mod context;
pub mod controller;
pub mod doctrine;
pub mod event_listener;
pub mod factory;
pub mod form;
pub mod grid;
mod inflector;
pub mod installer;
pub mod mailer;
pub mod order;
pub mod order_pay;
mod prepend;
pub mod price_history;
pub mod provider;
pub mod remover;
pub mod resolver;
pub mod resource;
mod resources;
mod schema_listeners;
pub mod section_resolver;
pub mod security;
pub mod shipping_method;
pub mod storage;
pub mod taxation;
pub mod twig;
pub mod validator;

use std::env;

use include_dir::{Dir, include_dir};
use package_bundle::{Package, Services};
use php2rs_compatibility_tools::value::ops::to_int;
use php2rs_compatibility_tools::value::{PhpArray, Value};
use resource_bundle::extension::register_resources;
use resource_bundle::mapping::add_mapping_pass;
use symfony_config::definition::builder::TreeBuilder;
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::class_metadata::ClassRegistry;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::exception::{Error, Result};

pub use crate::prepend::{Migrations, prepend_migrations};

/// The alias of the extension.
pub const ALIAS: &str = "sylius_core";

/// The version of Sylius that this is a port of.
pub const VERSION: &str = "2.3.6";

/// Gives the classes of the services their constructors.
pub fn register_classes(classes: &mut ClassRegistry) {
    schema_listeners::register_classes(classes);
    validator::constraints::cart_item_quantity_range_validator::register_class(classes);
}

/// The bundle of sylius/core-bundle.
#[derive(Debug)]
pub struct SyliusCoreBundle;

static FILES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/bundle");

impl Package for SyliusCoreBundle {
    const CLASS: &'static str = "Sylius\\Bundle\\CoreBundle\\SyliusCoreBundle";
    const EXTENSION: &'static str =
        "Sylius\\Bundle\\CoreBundle\\DependencyInjection\\SyliusCoreExtension";
    const PATH: &'static str = "sylius/sylius/src/Sylius/Bundle/CoreBundle";
    const FILES: &'static Dir<'static> = &FILES;

    fn declare() {
        constants::declare();
        controller::declare();
        grid::declare();
        form::declare();
        inflector::declare();
        twig::declare();
        validator::declare();
        resource::declare();
        remover::declare();
        order_pay::declare();
        mailer::declare();
        installer::declare();
        command_handler::declare();
        command_dispatcher::declare();
        command::declare();
        assigner::declare();
        taxation::declare();
        storage::declare();
        shipping_method::declare();
        security::declare();
        section_resolver::declare();
        resolver::declare();
        provider::declare();
        order::declare();
        factory::declare();
        context::declare();
        checkout::declare();
        catalog_promotion::declare();
        calculator::declare();
        association_hydrator::declare();
        price_history::declare();
        event_listener::declare();
        doctrine::declare();
    }

    fn build(container: &mut ContainerBuilder) -> Result<()> {
        add_mapping_pass::<Self>(container, ALIAS, "Sylius\\Component\\Core\\Model")?;
        compiler::add(container)
    }

    fn configuration() -> std::result::Result<TreeBuilder, symfony_config::Error> {
        configuration::tree()
    }

    fn load(config: &PhpArray, services: &Services<'_>) -> Result<()> {
        services.load("services/integrations/doctrine/orm")?;
        register_resources(
            ALIAS,
            "sylius",
            config,
            &config::array(config, "resources"),
            &mut services.container(),
        )?;
        services.load("services")?;
        set_telemetry_parameters(
            &config::array(config, "telemetry"),
            &mut services.container(),
        )?;
        set_parameters(config, &mut services.container())?;
        let environment = services.container().get_parameter("kernel.environment")?;
        if config::string(&environment).starts_with("test") {
            services.load("test_services")?;
        }
        set_filesystem(
            &config::array(config, "filesystem"),
            &mut services.container(),
        )?;
        attributes::register(&mut services.container());
        Ok(())
    }

    fn prepend(services: &Services<'_>) -> Option<Result<()>> {
        Some(prepend::prepend(&mut services.container()))
    }
}

/// The options that the services read as parameters.
fn set_parameters(config: &PhpArray, container: &mut ContainerBuilder) -> Result<()> {
    let section = |name: &str| config::array(config, name);
    let payment = config::array(&section("checkout"), "payment");
    let intervals = config::array(&section("orders_statistics"), "intervals_map");
    let batch_size = |name: &str| config::get(&section(name), "batch_size").clone();
    for (name, value) in [
        (
            "taxation.shipping_address_based_taxation",
            config::get(config, "shipping_address_based_taxation").clone(),
        ),
        (
            "order_by_identifier",
            config::get(config, "order_by_identifier").clone(),
        ),
        (
            "order_token_length",
            config::get(config, "order_token_length").clone(),
        ),
        (
            "catalog_promotions.batch_size",
            batch_size("catalog_promotions"),
        ),
        ("price_history.batch_size", batch_size("price_history")),
        ("orders_statistics.intervals_map", Value::from(intervals)),
        (
            "max_int_value",
            config::get(config, "max_int_value").clone(),
        ),
        (
            "allowed_images_mime_types",
            config::get(config, "allowed_images_mime_types").clone(),
        ),
        (
            "checkout.payment.allowed_states",
            config::get(&payment, "allowed_states").clone(),
        ),
        ("grids_configuration", config::get(config, "grid").clone()),
    ] {
        container.set_parameter(&format!("{ALIAS}.{name}"), value)?;
    }
    Ok(())
}

/// The service that stores the pictures.
fn set_filesystem(config: &PhpArray, container: &mut ContainerBuilder) -> Result<()> {
    let adapter = config::string(config::get(config, "adapter"));
    if !matches!(adapter.as_str(), "default" | "flysystem") {
        return Err(Error::invalid_argument(format!(
            "Invalid filesystem adapter \"{adapter}\" provided."
        )));
    }
    container.set_alias(
        "sylius.adapter.filesystem.default",
        "sylius.adapter.filesystem.flysystem",
    )?;
    container.set_alias(
        "Sylius\\Component\\Core\\Filesystem\\Adapter\\FilesystemAdapterInterface",
        "sylius.adapter.filesystem.default",
    )?;
    Ok(())
}

/// `configureTelemetry()`: an application can read these parameters, but
/// the service that sends the data of the shop is not ported.
fn set_telemetry_parameters(config: &PhpArray, container: &mut ContainerBuilder) -> Result<()> {
    let salt = if config::isset(config, "salt") {
        config::get(config, "salt").clone()
    } else {
        Value::from(config::string(&container.get_parameter("kernel.secret")?))
    };
    let timeout = env::var("SYLIUS_TELEMETRY_QUERY_TIMEOUT").map_or_else(
        |_| config::get(config, "query_timeout").clone(),
        |timeout| Value::from(to_int(&Value::from(timeout)).max(1000)),
    );
    let category = |name: &str| {
        let variable = format!("SYLIUS_TELEMETRY_{}", name.to_ascii_uppercase());
        env::var(variable).map_or_else(
            |_| config::get(config, name).clone(),
            |value| Value::from(!matches!(value.as_str(), "0" | "false")),
        )
    };
    for (name, value) in [
        ("enabled", category("enabled")),
        ("salt", salt),
        ("url", config::get(config, "url").clone()),
        ("query_timeout", timeout),
        ("business", category("business")),
        ("technical", category("technical")),
        ("plugins", category("plugins")),
    ] {
        container.set_parameter(&format!("{ALIAS}.telemetry.{name}"), value)?;
    }
    if container.has_parameter("sylius.security.api_admin_route") {
        let route = container.get_parameter("sylius.security.api_admin_route")?;
        container.set_parameter(
            &format!("{ALIAS}.telemetry.admin_route_prefix"),
            config::string(&route),
        )?;
    }
    container.set_parameter(&format!("{ALIAS}.telemetry.sylius_version"), VERSION)
}
