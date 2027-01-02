//! Port of sylius/customer-bundle: customers and their groups.
//!
//! Upstream: sylius/customer-bundle

pub mod doctrine;
pub mod form;
mod resources;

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

const ALIAS: &str = "sylius_customer";

/// The bundle of sylius/customer-bundle.
#[derive(Debug)]
pub struct SyliusCustomerBundle;

static FILES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/bundle");

impl Package for SyliusCustomerBundle {
    const CLASS: &'static str = "Sylius\\Bundle\\CustomerBundle\\SyliusCustomerBundle";
    const EXTENSION: &'static str =
        "Sylius\\Bundle\\CustomerBundle\\DependencyInjection\\SyliusCustomerExtension";
    const PATH: &'static str = "sylius/sylius/src/Sylius/Bundle/CustomerBundle";
    const FILES: &'static Dir<'static> = &FILES;

    fn declare() {
        form::declare();
        doctrine::declare();
    }

    fn build(container: &mut ContainerBuilder) -> Result<()> {
        add_mapping_pass::<Self>(container, ALIAS, "Sylius\\Component\\Customer\\Model")?;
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
