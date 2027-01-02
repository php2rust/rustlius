//! Port of sylius/addressing-bundle: addresses, countries, provinces and zones.
//!
//! Upstream: sylius/addressing-bundle

pub mod doctrine;
pub mod event_listener;
pub mod form;
pub mod repository;
mod resources;
pub mod twig;
pub mod validator;

use include_dir::{Dir, include_dir};
use package_bundle::{Package, Services};
use php2rs_compatibility_tools::value::PhpArray;
use resource_bundle::extension::register_resources;
use resource_bundle::mapping::add_mapping_pass;
use resource_bundle::resource_node::{add_driver, add_resources_section, add_validation_groups};
use symfony_config::definition::builder::TreeBuilder;
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::exception::Result;

use crate::resources::RESOURCES;

const ALIAS: &str = "sylius_addressing";

/// The bundle of sylius/addressing-bundle.
#[derive(Debug)]
pub struct SyliusAddressingBundle;

static FILES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/bundle");

impl Package for SyliusAddressingBundle {
    const CLASS: &'static str = "Sylius\\Bundle\\AddressingBundle\\SyliusAddressingBundle";
    const EXTENSION: &'static str =
        "Sylius\\Bundle\\AddressingBundle\\DependencyInjection\\SyliusAddressingExtension";
    const PATH: &'static str = "sylius/sylius/src/Sylius/Bundle/AddressingBundle";
    const FILES: &'static Dir<'static> = &FILES;

    fn declare() {
        form::declare();
        twig::declare();
        validator::declare();
        event_listener::declare();
        repository::declare();
        doctrine::declare();
    }

    fn build(container: &mut ContainerBuilder) -> Result<()> {
        add_mapping_pass::<Self>(container, ALIAS, "Sylius\\Component\\Addressing\\Model")?;
        Ok(())
    }

    fn configuration() -> std::result::Result<TreeBuilder, symfony_config::Error> {
        let tree = TreeBuilder::new(ALIAS)?;
        let root = tree.get_root_node().add_defaults_if_not_set().children();
        add_driver(&root)?;
        root.scalar_node("provider")?
            .default_value("sylius.province_name_provider")?;
        add_validation_groups(&root, "zone_member")?;
        add_resources_section(&root, &RESOURCES)?;
        root.array_node("scopes", None)?
            .use_attribute_as_key("name", true)
            .scalar_prototype()?;
        Ok(tree)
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
        services
            .container()
            .set_parameter("sylius.scope.zone", config::get(config, "scopes").clone())?;
        services.container().set_parameter(
            "sylius.addressing.zone_member.validation_groups",
            config::at(config::get(config, "zone_member"), "validation_groups").clone(),
        )?;
        Ok(())
    }
}
