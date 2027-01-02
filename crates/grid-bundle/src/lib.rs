//! Port of sylius/grid-bundle: lists with columns, filters and actions.
//!
//! Upstream: sylius/grid-bundle

mod attributes;
pub mod builder;
mod compiler;
pub mod config;
mod configuration;
mod constants;
pub mod doctrine;
pub mod field_types;
pub mod form;
pub mod grid;
pub mod parser;
pub mod provider;
pub mod registry;
pub mod renderer;
pub mod storage;
pub mod templating;
pub mod twig;

use include_dir::{Dir, include_dir};
use package_bundle::pass::add_passes;
use package_bundle::{Package, Services};
use php2rs_compatibility_tools::value::PhpArray;
use symfony_config::definition::builder::TreeBuilder;
use symfony_dependency_injection::bundle_support::config as settings;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::exception::Result;

/// The service files that need the class of another package.
const INTEGRATIONS: [(&str, &str); 3] = [
    ("Twig\\Environment", "twig"),
    (
        "Sylius\\Bundle\\CurrencyBundle\\SyliusCurrencyBundle",
        "sylius_currency_bundle",
    ),
    (
        "Doctrine\\Bundle\\DoctrineBundle\\DoctrineBundle",
        "doctrine/orm",
    ),
];

/// The bundle of sylius/grid-bundle.
#[derive(Debug)]
pub struct SyliusGridBundle;

static FILES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/bundle");

impl Package for SyliusGridBundle {
    const CLASS: &'static str = "Sylius\\Bundle\\GridBundle\\SyliusGridBundle";
    const EXTENSION: &'static str =
        "Sylius\\Bundle\\GridBundle\\DependencyInjection\\SyliusGridExtension";
    const PATH: &'static str = "sylius/grid-bundle/src/Bundle";
    const FILES: &'static Dir<'static> = &FILES;

    fn declare() {
        ::grid::declare();
        constants::declare();
        templating::declare();
        storage::declare();
        renderer::declare();
        registry::declare();
        provider::declare();
        parser::declare();
        grid::declare();
        form::declare();
        field_types::declare();
        doctrine::declare();
        config::declare();
        builder::declare();
        twig::declare();
    }

    fn build(container: &mut ContainerBuilder) -> Result<()> {
        add_passes(container, &compiler::PASSES)
    }

    fn configuration() -> std::result::Result<TreeBuilder, symfony_config::Error> {
        configuration::tree()
    }

    fn load(config: &PhpArray, services: &Services<'_>) -> Result<()> {
        services.load("services")?;
        let templates = settings::array(config, "templates");
        for name in ["action", "bulk_action", "filter"] {
            services.container().set_parameter(
                &format!("sylius.grid.templates.{name}"),
                settings::get(&templates, name).clone(),
            )?;
        }
        services.container().set_parameter(
            "sylius.grids_definitions",
            settings::get(config, "grids").clone(),
        )?;
        for (alias, id) in [
            ("renderer", "renderer.twig"),
            ("bulk_action_renderer", "bulk_action_renderer.twig"),
            ("data_extractor", "data_extractor.property_access"),
        ] {
            services
                .container()
                .set_alias(&format!("sylius.grid.{alias}"), format!("sylius.grid.{id}"))?;
        }
        for (class, file) in INTEGRATIONS {
            let classes = services.container().class_registry();
            if classes.class(class).is_some() {
                services.load(&format!("services/integrations/{file}"))?;
            }
        }
        attributes::register(&mut services.container());
        Ok(())
    }
}
