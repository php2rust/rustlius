//! Port of doctrine/doctrine-migrations-bundle: the changes of the
//! database, step by step.
//!
//! Upstream: doctrine/doctrine-migrations-bundle

mod compiler;
mod configuration;
mod extension;
pub mod schema_filter;
pub mod services;

use include_dir::{Dir, include_dir};
use package_bundle::pass::add_passes;
use package_bundle::{Package, Services};
use php2rs_compatibility_tools::value::PhpArray;
use symfony_config::definition::builder::TreeBuilder;
use symfony_dependency_injection::class_metadata::ClassRegistry;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::exception::Result;

/// Gives the classes of the services their constructors.
pub fn register_classes(classes: &mut ClassRegistry) {
    schema_filter::register_class(classes);
    services::register_classes(classes);
}

/// The bundle of doctrine/doctrine-migrations-bundle.
#[derive(Debug)]
pub struct DoctrineMigrationsBundle;

static FILES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/bundle");

impl Package for DoctrineMigrationsBundle {
    const CLASS: &'static str = "Doctrine\\Bundle\\MigrationsBundle\\DoctrineMigrationsBundle";
    const EXTENSION: &'static str =
        "Doctrine\\Bundle\\MigrationsBundle\\DependencyInjection\\DoctrineMigrationsExtension";
    const PATH: &'static str = "doctrine/doctrine-migrations-bundle";
    const CONFIG: &'static str = "config";
    const FILES: &'static Dir<'static> = &FILES;

    fn build(container: &mut ContainerBuilder) -> Result<()> {
        add_passes(container, &compiler::PASSES)
    }

    fn configuration() -> std::result::Result<TreeBuilder, symfony_config::Error> {
        configuration::tree()
    }

    fn load(config: &PhpArray, services: &Services<'_>) -> Result<()> {
        extension::load(config, services)
    }
}
