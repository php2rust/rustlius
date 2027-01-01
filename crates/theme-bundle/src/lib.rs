//! Port of sylius/theme-bundle: themes that replace templates, pictures
//! and translations.
//!
//! Upstream: sylius/theme-bundle

mod compiler;
mod configuration;
mod sources;

use include_dir::{Dir, include_dir};
use package_bundle::pass::add_passes;
use package_bundle::{Package, Services};
use php2rs_compatibility_tools::value::PhpArray;
use symfony_config::definition::builder::TreeBuilder;
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::exception::Result;

/// The option and the service file of each integration.
const INTEGRATIONS: [(&str, &str); 3] = [
    ("assets", "assets"),
    ("templating", "templates"),
    ("translations", "translations"),
];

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

    fn build(container: &mut ContainerBuilder) -> Result<()> {
        add_passes(container, &compiler::PASSES)
    }

    fn configuration() -> std::result::Result<TreeBuilder, symfony_config::Error> {
        configuration::tree()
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
