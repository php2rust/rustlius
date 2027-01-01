//! Port of sylius/admin-bundle: the administration of the shop.
//!
//! Upstream: sylius/admin-bundle

use include_dir::{Dir, include_dir};
use package_bundle::{Package, Services};
use php2rs_compatibility_tools::value::PhpArray;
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
        for (name, value) in [
            (
                "notification.enabled",
                config::get(&notifications, "enabled"),
            ),
            (
                "notification.hub_enabled",
                config::get(&notifications, "hub_enabled"),
            ),
            (
                "notification.frequency",
                config::get(&notifications, "frequency"),
            ),
            (
                "twig.payment_method.excluded_gateways",
                config::get(&payment_method, "excluded_gateways"),
            ),
        ] {
            services
                .container()
                .set_parameter(&format!("sylius.admin.{name}"), value.clone())?;
        }
        let shop = services.has_bundle("SyliusShopBundle")?;
        if shop {
            services.load("services/integrations/shop")?;
        }
        services
            .container()
            .set_parameter("sylius.admin.shop_enabled", shop)?;
        services.load("services")
    }
}
