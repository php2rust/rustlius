//! Port of sylius-labs/doctrine-migrations-extra-bundle: migrations of
//! several packages run in the order of their dependencies.
//!
//! Upstream: sylius-labs/doctrine-migrations-extra-bundle

mod comparator;

use include_dir::{Dir, include_dir};
use package_bundle::{Package, Services};
use php2rs_compatibility_tools::value::PhpArray;
use symfony_config::definition::builder::TreeBuilder;
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::class_metadata::ClassRegistry;
use symfony_dependency_injection::exception::Result;

/// Gives the classes of the services their constructors.
pub fn register_classes(classes: &mut ClassRegistry) {
    comparator::register_class(classes);
}

/// The bundle of sylius-labs/doctrine-migrations-extra-bundle.
#[derive(Debug)]
pub struct SyliusLabsDoctrineMigrationsExtraBundle;

static FILES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/bundle");

impl Package for SyliusLabsDoctrineMigrationsExtraBundle {
    const CLASS: &'static str =
        "SyliusLabs\\DoctrineMigrationsExtraBundle\\SyliusLabsDoctrineMigrationsExtraBundle";
    const EXTENSION: &'static str = "SyliusLabs\\DoctrineMigrationsExtraBundle\\DependencyInjection\\SyliusLabsDoctrineMigrationsExtraExtension";
    const PATH: &'static str = "sylius-labs/doctrine-migrations-extra-bundle/src";
    const FILES: &'static Dir<'static> = &FILES;

    fn configuration() -> std::result::Result<TreeBuilder, symfony_config::Error> {
        let tree = TreeBuilder::new("sylius_labs_doctrine_migrations_extra")?;
        tree.get_root_node()
            .children()
            .array_node("migrations", None)?
            .use_attribute_as_key("subject", true)
            .array_prototype()?
            .perform_no_deep_merging()
            .scalar_prototype()?;
        Ok(tree)
    }

    fn load(config: &PhpArray, services: &Services<'_>) -> Result<()> {
        services.load("services")?;
        services
            .container()
            .get_definition(
                "SyliusLabs\\DoctrineMigrationsExtraBundle\\Comparator\\TopologicalVersionComparator",
            )?
            .set_argument(0, config::get(config, "migrations").clone());
        Ok(())
    }
}
