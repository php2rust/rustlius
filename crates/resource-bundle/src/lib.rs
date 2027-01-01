//! Port of sylius/resource-bundle: from the configuration of a resource
//! (an entity with its controller, repository, factory and form) it makes
//! the services of that resource.
//!
//! - [`SyliusResourceBundle`] is the bundle;
//! - [`extension::register_resources`] and [`mapping::add_mapping_pass`]
//!   are what the bundles with resources take from
//!   `AbstractResourceExtension` and `AbstractResourceBundle`;
//! - [`resource_node`] writes the nodes of their configuration.
//!
//! The drivers for MongoDB and PHPCR and the bridge to
//! winzou/state-machine-bundle are not ported: their libraries have no
//! port.
//!
//! Upstream: sylius/resource-bundle src/Bundle/SyliusResourceBundle.php

pub mod compiler;
mod configuration;
pub mod context;
pub mod controller;
pub mod doctrine;
pub mod driver;
pub mod expression_language;
pub mod extension;
pub mod form;
pub mod grid;
mod listeners;
pub mod mapping;
mod mapping_driver_chain;
pub mod metadata;
pub mod metadata_object;
mod pagerfanta;
pub mod provider;
pub mod registry;
mod repository_factory;
pub mod resource_node;
pub mod routing;
pub mod storage;
pub mod twig;
pub mod validator;

use std::sync::Arc;

use include_dir::{Dir, include_dir};
use package_bundle::pass::{add_pass, add_passes};
use package_bundle::{Package, PackageExtension, Services};
use php2rs_compatibility_tools::value::PhpArray;
use symfony_config::definition::builder::TreeBuilder;
use symfony_dependency_injection::class_metadata::ClassRegistry;
use symfony_dependency_injection::compiler::PassType;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::exception::Result;

/// Gives the classes of the services their constructors.
pub fn register_classes(classes: &mut ClassRegistry) {
    registry::register_classes(classes);
    listeners::register_classes(classes);
    mapping_driver_chain::register_classes(classes);
    repository_factory::register_classes(classes);
    routing::resource_loader::register_classes(classes);
}

/// The bundle of sylius/resource-bundle.
#[derive(Debug)]
pub struct SyliusResourceBundle;

static FILES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/bundle");

impl Package for SyliusResourceBundle {
    const CLASS: &'static str = "Sylius\\Bundle\\ResourceBundle\\SyliusResourceBundle";
    const EXTENSION: &'static str =
        "Sylius\\Bundle\\ResourceBundle\\DependencyInjection\\SyliusResourceExtension";
    const PATH: &'static str = "sylius/resource-bundle/src/Bundle";
    const FILES: &'static Dir<'static> = &FILES;

    fn declare() {
        twig::declare();
        provider::declare();
        routing::declare();
        grid::declare();
        form::declare();
        expression_language::declare();
        controller::declare();
        context::declare();
        validator::declare();
        ::registry::declare();
        storage::declare();
        doctrine::declare();
    }

    fn build(container: &mut ContainerBuilder) -> Result<()> {
        add_passes(container, &compiler::PASSES)?;
        add_pass(
            container,
            compiler::TARGET_ENTITIES_PASS,
            compiler::resolve_target_entities,
            PassType::BeforeOptimization,
            1,
        )?;
        container.register_extension(Arc::new(PackageExtension::<pagerfanta::Bridge>::new()));
        // After all passes of BabDevPagerfantaBundle.
        add_pass(
            container,
            pagerfanta::PASS,
            pagerfanta::process,
            PassType::BeforeOptimization,
            -1,
        )
    }

    fn configuration() -> std::result::Result<TreeBuilder, symfony_config::Error> {
        configuration::tree()
    }

    fn load(config: &PhpArray, services: &Services<'_>) -> Result<()> {
        extension::load(config, services)
    }

    fn prepend(services: &Services<'_>) -> Option<Result<()>> {
        extension::prepend(&mut services.container());
        Some(Ok(()))
    }
}
