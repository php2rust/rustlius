//! Port of sylius/admin-bundle: the administration of the shop.
//!
//! Upstream: sylius/admin-bundle

pub mod action;
pub mod command;
pub mod command_handler;
mod constants;
pub mod context;
pub mod controller;
pub mod doctrine;
pub mod event;
pub mod event_listener;
pub mod exception;
pub mod form;
pub mod generator;
pub mod grid;
pub mod menu;
pub mod notification;
pub mod pending_action;
pub mod provider;
pub mod section_resolver;
pub mod twig;

use include_dir::{Dir, include_dir};
use package_bundle::{Package, Services};
use php2rs_compatibility_tools::value::{PhpArray, Value};
use symfony_config::definition::builder::TreeBuilder;
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::exception::Result;

/// The bundle of sylius/admin-bundle.
#[derive(Debug)]
pub struct SyliusAdminBundle;

static FILES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/bundle");

impl Package for SyliusAdminBundle {
    const CLASS: &'static str = "Sylius\\Bundle\\AdminBundle\\SyliusAdminBundle";
    const EXTENSION: &'static str =
        "Sylius\\Bundle\\AdminBundle\\DependencyInjection\\SyliusAdminExtension";
    const PATH: &'static str = "sylius/sylius/src/Sylius/Bundle/AdminBundle";
    const FILES: &'static Dir<'static> = &FILES;

    fn declare() {
        menu::declare();
        grid::declare();
        action::declare();
        constants::declare();
        controller::declare();
        twig::declare();
        section_resolver::declare();
        provider::declare();
        pending_action::declare();
        notification::declare();
        generator::declare();
        exception::declare();
        form::declare();
        event_listener::declare();
        event::declare();
        doctrine::declare();
        command_handler::declare();
        command::declare();
        context::declare();
    }

    fn configuration() -> std::result::Result<TreeBuilder, symfony_config::Error> {
        let tree = TreeBuilder::new("sylius_admin")?;
        let root = tree.get_root_node().children();
        let notifications = root
            .array_node("notifications", None)?
            .add_defaults_if_not_set()
            .children();
        notifications.boolean_node("enabled")?.default_true()?;
        notifications.boolean_node("hub_enabled")?.default_true()?;
        // One day, in minutes.
        notifications
            .integer_node("frequency")?
            .default_value(1440_i64)?;
        let gateways = root
            .array_node("twig", None)?
            .add_defaults_if_not_set()
            .children()
            .array_node("payment_method", None)?
            .add_defaults_if_not_set()
            .children()
            .array_node("excluded_gateways", None)?;
        gateways.scalar_prototype()?;
        gateways.default_value(PhpArray::new())?;
        Ok(tree)
    }

    fn load(config: &PhpArray, services: &Services<'_>) -> Result<()> {
        let notifications = config::array(config, "notifications");
        let payment_method = config::array(&config::array(config, "twig"), "payment_method");
        let shop = services.has_bundle("SyliusShopBundle")?;
        for (name, value) in [
            (
                "notification.enabled",
                config::get(&notifications, "enabled").clone(),
            ),
            (
                "notification.hub_enabled",
                config::get(&notifications, "hub_enabled").clone(),
            ),
            (
                "notification.frequency",
                config::get(&notifications, "frequency").clone(),
            ),
            ("shop_enabled", Value::Bool(shop)),
            (
                "twig.payment_method.excluded_gateways",
                config::get(&payment_method, "excluded_gateways").clone(),
            ),
        ] {
            services
                .container()
                .set_parameter(&format!("sylius.admin.{name}"), value)?;
        }
        if shop {
            services.load("services/integrations/shop")?;
        }
        services.load("services")
    }
}
