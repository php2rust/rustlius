//! Port of sylius/theme-bundle: themes that replace templates, pictures
//! and translations.
//!
//! Upstream: sylius/theme-bundle

pub mod asset;
mod compiler;
pub mod configuration;
pub mod context;
mod extension_configuration;
pub mod factory;
pub mod filesystem;
pub mod form;
pub mod hierarchy_provider;
pub mod loader;
pub mod locator;
pub mod model;
pub mod repository;
mod sources;
pub mod translation;
pub mod twig;

use include_dir::{Dir, include_dir};
use package_bundle::pass::add_passes;
use package_bundle::{Package, Services};
use php2rs_compatibility_tools::value::PhpArray;
use symfony_config::definition::builder::TreeBuilder;
use symfony_dependency_injection::ClassRegistry;
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::exception::Result;

/// The option and the service file of each integration.
const INTEGRATIONS: [(&str, &str); 3] = [
    ("assets", "assets"),
    ("templating", "templates"),
    ("translations", "translations"),
];

/// Gives the translators of the bundle their constructors.
pub fn register_classes(classes: &mut ClassRegistry) {
    translation::translator::register(classes);
    translation::theme_aware_translator::register(classes);
}

/// The bundle of sylius/theme-bundle.
#[derive(Debug)]
pub struct SyliusThemeBundle;

static FILES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/bundle");

impl Package for SyliusThemeBundle {
    const CLASS: &'static str = "Sylius\\Bundle\\ThemeBundle\\SyliusThemeBundle";
    const EXTENSION: &'static str =
        "Sylius\\Bundle\\ThemeBundle\\DependencyInjection\\SyliusThemeExtension";
    const PATH: &'static str = "sylius/theme-bundle/src";
    const FILES: &'static Dir<'static> = &FILES;

    fn declare() {
        twig::declare();
        translation::declare();
        repository::declare();
        model::declare();
        locator::declare();
        loader::declare();
        hierarchy_provider::declare();
        filesystem::declare();
        form::declare();
        factory::declare();
        configuration::declare();
        context::declare();
        asset::declare();
    }

    fn build(container: &mut ContainerBuilder) -> Result<()> {
        add_passes(container, &compiler::PASSES)
    }

    fn configuration() -> std::result::Result<TreeBuilder, symfony_config::Error> {
        extension_configuration::tree()
    }

    fn load(config: &PhpArray, services: &Services<'_>) -> Result<()> {
        const CONTEXT: &str = "Sylius\\Bundle\\ThemeBundle\\Context\\ThemeContextInterface";
        services.load("services")?;
        for (option, file) in INTEGRATIONS {
            if !config::truthy(&config::array(config, option), "enabled") {
                continue;
            }
            services.load(&format!("services/integrations/{file}"))?;
            if config::truthy(config, "legacy_mode") {
                services.load(&format!("services/integrations/legacy_{file}"))?;
            }
        }
        let mut container = services.container();
        sources::add(&config::array(config, "sources"), &mut container)?;
        container.set_alias(CONTEXT, config::string(config::get(config, "context")))?;
        container
            .set_alias("sylius.context.theme", CONTEXT)?
            .set_deprecated(
                "sylius/theme-bundle",
                "2.0",
                "\"%alias_id%\" service is deprecated since Sylius/ThemeBundle 2.0 and will be removed in 3.0.",
            )?;
        Ok(())
    }
}
