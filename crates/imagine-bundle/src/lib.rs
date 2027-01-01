//! Port of liip/imagine-bundle: pictures in the sizes and formats of
//! named sets of filters.
//!
//! The resolver `aws_s3` and the messages of Enqueue are not ported.
//!
//! Upstream: liip/imagine-bundle

pub mod binary;
mod configuration;
pub mod events;
pub mod exception;
mod factory;
mod gd;
pub mod imagine;
pub mod model;
mod names;
mod pass;
pub mod templating;

use include_dir::{Dir, include_dir};
use package_bundle::pass::{add_pass, add_passes};
use package_bundle::value::replace_recursive;
use package_bundle::{Package, Services};
use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use symfony_config::definition::builder::TreeBuilder;
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::compiler::PassType;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::definition::Definition;
use symfony_dependency_injection::exception::Result;

/// The service that finds the type of a file.
const MIME_TYPES: &str = "liip_imagine.mime_types";
const FILTER_RUNTIME: &str = "liip_imagine.templating.filter_runtime";

/// The bundle of liip/imagine-bundle.
#[derive(Debug)]
pub struct ImagineBundle;

static FILES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/bundle");

impl Package for ImagineBundle {
    const CLASS: &'static str = "Liip\\ImagineBundle\\LiipImagineBundle";
    const EXTENSION: &'static str =
        "Liip\\ImagineBundle\\DependencyInjection\\LiipImagineExtension";
    const PATH: &'static str = "liip/imagine-bundle";
    const FILES: &'static Dir<'static> = &FILES;

    fn declare() {
        templating::declare();
        model::declare();
        gd::declare();
        imagine::declare();
        exception::declare();
        events::declare();
        binary::declare();
    }

    fn build(container: &mut ContainerBuilder) -> Result<()> {
        add_pass(
            container,
            "Liip\\ImagineBundle\\DependencyInjection\\Compiler\\AssetsVersionCompilerPass",
            pass::set_assets_version,
            PassType::BeforeRemoving,
            0,
        )?;
        add_passes(container, &pass::PASSES)?;
        for (interface, tag) in [
            (
                "Liip\\ImagineBundle\\Imagine\\Filter\\Loader\\LoaderInterface",
                pass::FILTER_LOADER,
            ),
            (
                "Liip\\ImagineBundle\\Imagine\\Filter\\PostProcessor\\PostProcessorInterface",
                pass::POST_PROCESSOR,
            ),
            (
                "Liip\\ImagineBundle\\Binary\\Loader\\LoaderInterface",
                pass::BINARY_LOADER,
            ),
        ] {
            container
                .register_for_autoconfiguration(interface)
                .add_tag(tag, PhpArray::new());
        }
        Ok(())
    }

    fn configuration() -> std::result::Result<TreeBuilder, symfony_config::Error> {
        configuration::tree(true)
    }

    fn configuration_of(
        configs: &[Value],
    ) -> std::result::Result<TreeBuilder, symfony_config::Error> {
        names::warn(configs);
        configuration::tree(names::normalizes(configs) != Some(false))
    }

    fn load(config: &PhpArray, services: &Services<'_>) -> Result<()> {
        add_factories(&mut services.container(), config)?;
        services.load("imagine")?;
        add_twig(&config::array(config, "twig"), services)?;
        services.load("commands")?;
        if config::truthy(&config::array(config, "messenger"), "enabled") {
            services.load("messenger")?;
        }
        if config::truthy(config, "enqueue") {
            services.load("enqueue")?;
        }
        if config::truthy(config, "templating") {
            services.load("templating")?;
        }
        if config::string(config::get(config, "driver")) == "vips" {
            services.load("imagine_vips")?;
        }
        let mut container = services.container();
        add_aliases(&mut container, config)?;
        add_controller(&mut container, &config::array(config, "controller"))?;
        add_filter_sets(&mut container, config)?;
        let mime_types = Value::from(container.get_definition(MIME_TYPES)?);
        container
            .get_definition("liip_imagine.binary.mime_type_guesser")?
            .replace_argument(0, mime_types.clone())?;
        container
            .get_definition("liip_imagine.data.manager")?
            .replace_argument(1, mime_types)?;
        Ok(())
    }

    fn prepend(services: &Services<'_>) -> Option<Result<()>> {
        let mut container = services.container();
        if container.has_extension("twig") {
            let themes = php_array!["@LiipImagine/Form/form_div_layout.html.twig"];
            container.prepend_extension_config("twig", php_array!["form_themes" => themes]);
        }
        Some(Ok(()))
    }
}

/// The places where pictures come from and where they go.
fn add_factories(container: &mut ContainerBuilder, config: &PhpArray) -> Result<()> {
    const CLASS: &str = "Symfony\\Component\\Mime\\MimeTypes";
    let mime_types = Definition::new(Some(CLASS), PhpArray::new());
    mime_types.set_factory(php_array![CLASS, "getDefault"]);
    container.set_definition(MIME_TYPES, mime_types)?;
    for name in ["resolvers", "loaders"] {
        container.set_parameter(
            &format!("liip_imagine.{name}"),
            config::get(config, name).clone(),
        )?;
    }
    for (name, resolver) in &config::array(config, "resolvers") {
        factory::resolver::create(container, &config::key(name), resolver)?;
    }
    for (name, loader) in &config::array(config, "loaders") {
        factory::loader::create(container, &config::key(name), loader)?;
    }
    Ok(())
}

/// `loadTwig()`.
fn add_twig(twig: &PhpArray, services: &Services<'_>) -> Result<()> {
    match config::string(config::get(twig, "mode")).as_str() {
        "legacy" => services.load("imagine_twig_mode_legacy"),
        "lazy" => {
            services.load("imagine_twig_mode_lazy")?;
            if config::isset(twig, "assets_version") {
                services
                    .container()
                    .get_definition(FILTER_RUNTIME)?
                    .set_argument(1, config::get(twig, "assets_version").clone());
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

/// The driver and the names of the managers by class.
fn add_aliases(container: &mut ContainerBuilder, config: &PhpArray) -> Result<()> {
    let driver = format!(
        "liip_imagine.{}",
        config::string(config::get(config, "driver"))
    );
    container.set_parameter("liip_imagine.driver_service", driver.as_str())?;
    container.set_alias("liip_imagine", driver)?;
    for (class, id) in [
        (
            "Liip\\ImagineBundle\\Imagine\\Cache\\CacheManager",
            "liip_imagine.cache.manager",
        ),
        (
            "Liip\\ImagineBundle\\Imagine\\Data\\DataManager",
            "liip_imagine.data.manager",
        ),
        (
            "Liip\\ImagineBundle\\Imagine\\Filter\\FilterManager",
            "liip_imagine.filter.manager",
        ),
    ] {
        container.set_alias(class, id)?.set_public(false);
    }
    Ok(())
}

fn add_controller(container: &mut ContainerBuilder, controller: &PhpArray) -> Result<()> {
    let debug = match config::get(controller, "debug") {
        Value::Null => Value::from("%kernel.debug%"),
        debug => debug.clone(),
    };
    container
        .get_definition("liip_imagine.controller.config")?
        .replace_argument(0, config::get(controller, "redirect_response_code").clone())?
        .replace_argument(1, debug)?;
    Ok(())
}

/// The sets of filters, with the default settings.
fn add_filter_sets(container: &mut ContainerBuilder, config: &PhpArray) -> Result<()> {
    let defaults = config::array(config, "default_filter_set_settings");
    let mut sets = PhpArray::new();
    for (name, set) in &config::array(config, "filter_sets") {
        let set = set.as_array().cloned().unwrap_or_default();
        sets.insert(
            name.clone(),
            Value::Array(replace_recursive(&defaults, &set)),
        );
    }
    let controller = config::array(config, "controller");
    let action = |name| config::get(&controller, name).clone();
    let mut webp = config::array(config, "webp");
    let generate = config::get(&webp, "generate").clone();
    webp.remove(&"generate".into());
    for (name, value) in [
        (
            "cache.resolver.default",
            config::get(config, "cache").clone(),
        ),
        (
            "default_image",
            config::get(config, "default_image").clone(),
        ),
        ("filter_sets", Value::Array(sets)),
        (
            "binary.loader.default",
            config::get(config, "data_loader").clone(),
        ),
        ("controller.filter_action", action("filter_action")),
        (
            "controller.filter_runtime_action",
            action("filter_runtime_action"),
        ),
        ("webp.generate", generate),
        ("webp.options", Value::Array(webp)),
    ] {
        container.set_parameter(&format!("liip_imagine.{name}"), value)?;
    }
    Ok(())
}
