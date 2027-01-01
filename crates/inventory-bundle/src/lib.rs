//! Port of sylius/inventory-bundle: the stock.
//!
//! Upstream: sylius/inventory-bundle

mod resources;
pub mod twig;
pub mod validator;

use include_dir::{Dir, include_dir};
use package_bundle::{Package, Services};
use php2rs_compatibility_tools::value::PhpArray;
use resource_bundle::extension::register_resources;
use resource_bundle::mapping::add_mapping_pass;
use resource_bundle::resource_node::resources_tree;
use symfony_config::definition::builder::TreeBuilder;
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::exception::Result;

use crate::resources::RESOURCES;

const ALIAS: &str = "sylius_inventory";

/// The bundle of sylius/inventory-bundle.
#[derive(Debug)]
pub struct SyliusInventoryBundle;

static FILES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/bundle");

impl Package for SyliusInventoryBundle {
    const CLASS: &'static str = "Sylius\\Bundle\\InventoryBundle\\SyliusInventoryBundle";
    const EXTENSION: &'static str =
        "Sylius\\Bundle\\InventoryBundle\\DependencyInjection\\SyliusInventoryExtension";
    const PATH: &'static str = "sylius/sylius/src/Sylius/Bundle/InventoryBundle";
    const FILES: &'static Dir<'static> = &FILES;

    fn declare() {
        twig::declare();
        validator::declare();
    }

    fn build(container: &mut ContainerBuilder) -> Result<()> {
        add_mapping_pass::<Self>(container, ALIAS, "Sylius\\Component\\Inventory\\Model")?;
        Ok(())
    }

    fn configuration() -> std::result::Result<TreeBuilder, symfony_config::Error> {
        resources_tree(ALIAS, &RESOURCES)
    }

    fn load(config: &PhpArray, services: &Services<'_>) -> Result<()> {
        register_resources(
            ALIAS,
            "sylius",
            config,
            &config::array(config, "resources"),
            &mut services.container(),
        )?;
        services.load("services")?;
        Ok(())
    }
}
