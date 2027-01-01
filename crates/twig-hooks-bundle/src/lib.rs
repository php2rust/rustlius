//! Port of sylius/twig-hooks: places in the pages where the shop, its
//! plugins and the application put templates and components.
//!
//! Upstream: sylius/twig-hooks

mod configuration;
mod hookables;

use include_dir::{Dir, include_dir};
use package_bundle::{Package, Services};
use php2rs_compatibility_tools::value::PhpArray;
use symfony_config::definition::builder::TreeBuilder;
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::exception::Result;

/// The bundle of sylius/twig-hooks.
#[derive(Debug)]
pub struct SyliusTwigHooksBundle;

static FILES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/bundle");

impl Package for SyliusTwigHooksBundle {
    const CLASS: &'static str = "Sylius\\TwigHooks\\SyliusTwigHooksBundle";
    const EXTENSION: &'static str =
        "Sylius\\TwigHooks\\DependencyInjection\\SyliusTwigHooksExtension";
    const PATH: &'static str = "sylius/twig-hooks";
    const CONFIG: &'static str = "config";
    const FILES: &'static Dir<'static> = &FILES;

    fn configuration() -> std::result::Result<TreeBuilder, symfony_config::Error> {
        configuration::tree()
    }

    fn load(config: &PhpArray, services: &Services<'_>) -> Result<()> {
        services.load("services")?;
        let is_debug = {
            let container = services.container();
            container.has_parameter("kernel.debug")
                && container.get_parameter("kernel.debug")?.is_truthy()
        };
        if is_debug {
            services.load("services/debug/twig_events")?;
        }
        let mut container = services.container();
        hookables::register(config, &mut container)?;
        for name in ["enable_autoprefixing", "hook_name_section_separator"] {
            container.set_parameter(
                &format!("sylius_twig_hooks.{name}"),
                config::get(config, name).clone(),
            )?;
        }
        Ok(())
    }
}
