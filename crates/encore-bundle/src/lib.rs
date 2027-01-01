//! Port of symfony/webpack-encore-bundle: the scripts and styles that
//! Webpack Encore built.
//!
//! Upstream: symfony/webpack-encore-bundle

pub mod asset;
pub mod cache_warmer;
mod configuration;
pub mod event;
pub mod event_listener;
pub mod exception;
pub mod twig;

use include_dir::{Dir, include_dir};
use package_bundle::registry::reference;
use package_bundle::{Package, Services};
use php2rs_compatibility_tools::value::url::rawurlencode;
use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use symfony_config::definition::builder::TreeBuilder;
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::compiler::ServiceLocatorTagPass;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::container_interface::InvalidBehavior;
use symfony_dependency_injection::exception::Result;
use symfony_dependency_injection::reference::Reference;

/// The build of `output_path`.
const DEFAULT_BUILD: &str = "_default";

/// The bundle of symfony/webpack-encore-bundle.
#[derive(Debug)]
pub struct WebpackEncoreBundle;

static FILES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/bundle");

impl Package for WebpackEncoreBundle {
    const CLASS: &'static str = "Symfony\\WebpackEncoreBundle\\WebpackEncoreBundle";
    const EXTENSION: &'static str =
        "Symfony\\WebpackEncoreBundle\\DependencyInjection\\WebpackEncoreExtension";
    const PATH: &'static str = "symfony/webpack-encore-bundle/src";
    const FILES: &'static Dir<'static> = &FILES;

    fn declare() {
        twig::declare();
        exception::declare();
        event_listener::declare();
        event::declare();
        cache_warmer::declare();
        asset::declare();
    }

    fn configuration() -> std::result::Result<TreeBuilder, symfony_config::Error> {
        configuration::tree()
    }

    fn load(config: &PhpArray, services: &Services<'_>) -> Result<()> {
        services.load("services")?;
        let mut container = services.container();
        let has_default = *config::get(config, "output_path") != Value::Bool(false);
        let mut builds = Vec::new();
        if has_default {
            let path = config::string(config::get(config, "output_path"));
            builds.push((DEFAULT_BUILD.to_owned(), path));
        }
        for (name, path) in &config::array(config, "builds") {
            builds.push((config::key(name), config::string(path)));
        }
        add_builds(&mut container, config, &builds)?;
        if has_default {
            container
                .get_definition("webpack_encore.entrypoint_lookup_collection")?
                .set_argument(1, DEFAULT_BUILD);
            container.set_alias(
                "Symfony\\WebpackEncoreBundle\\Asset\\EntrypointLookupInterface",
                service_id(DEFAULT_BUILD),
            )?;
        }
        let mut attributes = PhpArray::new();
        let crossorigin = config::get(config, "crossorigin");
        if *crossorigin != Value::Bool(false) {
            attributes.insert("crossorigin", crossorigin.clone());
        }
        container
            .get_definition("webpack_encore.tag_renderer")?
            .replace_argument(2, attributes)?
            .replace_argument(3, config::get(config, "script_attributes").clone())?
            .replace_argument(4, config::get(config, "link_attributes").clone())?;
        if !config::truthy(config, "preload") {
            container.remove_definition("webpack_encore.preload_assets_event_listener");
        }
        Ok(())
    }
}

fn service_id(build: &str) -> String {
    format!("webpack_encore.entrypoint_lookup[{build}]")
}

/// The service of each build, and the services that know all of them.
fn add_builds(
    container: &mut ContainerBuilder,
    config: &PhpArray,
    builds: &[(String, String)],
) -> Result<()> {
    let mut factories = PhpArray::new();
    let mut cache_keys = PhpArray::new();
    for (name, path) in builds {
        let file = format!("{path}/entrypoints.json");
        let cache = if config::truthy(config, "cache") {
            reference("webpack_encore.cache")
        } else {
            Value::Null
        };
        container
            .register(
                &service_id(name),
                Some("Symfony\\WebpackEncoreBundle\\Asset\\EntrypointLookup"),
            )?
            .set_arguments(php_array![
                file.as_str(),
                cache,
                name.as_str(),
                config::get(config, "strict_mode").clone(),
                Value::from(Reference::with_behavior(
                    "http_client",
                    InvalidBehavior::Null
                )),
            ])
            .add_tag("kernel.reset", php_array!["method" => "reset"]);
        factories.insert(name.as_str(), reference(service_id(name)));
        let key = if name == DEFAULT_BUILD {
            name.clone()
        } else {
            String::from_utf8_lossy(&rawurlencode(name.as_bytes())).into_owned()
        };
        cache_keys.insert(key.as_str(), Value::from(file));
    }
    let names = PhpArray::list(factories.keys().cloned().map(Value::from));
    container
        .get_definition("webpack_encore.exception_listener")?
        .replace_argument(1, names.clone())?;
    container
        .get_definition("webpack_encore.entrypoint_lookup.cache_warmer")?
        .replace_argument(0, cache_keys)?;
    let locator = ServiceLocatorTagPass::register(container, &factories, None)?;
    container
        .get_definition("webpack_encore.entrypoint_lookup_collection")?
        .replace_argument(0, locator)?;
    container
        .get_definition("Symfony\\WebpackEncoreBundle\\EventListener\\ResetAssetsEventListener")?
        .set_argument(1, names);
    Ok(())
}
