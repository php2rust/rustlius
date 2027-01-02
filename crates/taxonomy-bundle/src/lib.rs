//! Port of sylius/taxonomy-bundle: the tree of taxons (categories).
//!
//! Upstream: sylius/taxonomy-bundle

pub mod doctrine;
pub mod form;
pub mod provider;
pub mod repository;
mod resources;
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

const ALIAS: &str = "sylius_taxonomy";

/// The bundle of sylius/taxonomy-bundle.
#[derive(Debug)]
pub struct SyliusTaxonomyBundle;

static FILES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/bundle");

impl Package for SyliusTaxonomyBundle {
    const CLASS: &'static str = "Sylius\\Bundle\\TaxonomyBundle\\SyliusTaxonomyBundle";
    const EXTENSION: &'static str =
        "Sylius\\Bundle\\TaxonomyBundle\\DependencyInjection\\SyliusTaxonomyExtension";
    const PATH: &'static str = "sylius/sylius/src/Sylius/Bundle/TaxonomyBundle";
    const FILES: &'static Dir<'static> = &FILES;

    fn declare() {
        form::declare();
        validator::declare();
        repository::declare();
        provider::declare();
        doctrine::declare();
    }

    fn build(container: &mut ContainerBuilder) -> Result<()> {
        add_mapping_pass::<Self>(container, ALIAS, "Sylius\\Component\\Taxonomy\\Model")?;
        Ok(())
    }

    fn configuration() -> std::result::Result<TreeBuilder, symfony_config::Error> {
        resources_tree(ALIAS, &RESOURCES)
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
        Ok(())
    }
}
