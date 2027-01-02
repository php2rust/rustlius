//! Port of the bundle of api-platform/symfony: the HTTP API of the
//! resources.
//!
//! The packages `api-platform/graphql`, `doctrine-odm`, `elasticsearch`,
//! `json-api`, `hal` and `mcp`, the maker, Mercure and the JSON streamer
//! are not ported. An application that enables one of them gets the error
//! that PHP gives when the package is not installed. The commands that
//! change PHP files to a newer version are left out.
//!
//! Upstream: api-platform/symfony Bundle

mod api_loader;
mod autoconfiguration;
mod configuration;
mod features;
mod formats;
mod hydra_name_converter;
mod names;
mod parameters;
mod pass;
mod resources;
mod serializer;
mod validator;

use include_dir::{Dir, include_dir};
use package_bundle::{Package, Services};
use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use symfony_config::definition::builder::TreeBuilder;
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::class_metadata::ClassRegistry;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::container_interface::InvalidBehavior;
use symfony_dependency_injection::exception::Result;
use symfony_dependency_injection::reference::Reference;

use crate::formats::Formats;
use crate::parameters::HIDE_HYDRA;
use crate::resources::ResourceFiles;

/// Gives the classes of the services their constructors.
pub fn register_classes(classes: &mut ClassRegistry) {
    api_loader::register_classes(classes);
    serializer::register_classes(classes);
    validator::register_classes(classes);
}

/// The bundle of api-platform/symfony.
#[derive(Debug)]
pub struct ApiPlatformBundle;

static FILES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/bundle");

impl Package for ApiPlatformBundle {
    const CLASS: &'static str = "ApiPlatform\\Symfony\\Bundle\\ApiPlatformBundle";
    const EXTENSION: &'static str =
        "ApiPlatform\\Symfony\\Bundle\\DependencyInjection\\ApiPlatformExtension";
    const PATH: &'static str = "api-platform/symfony/Bundle";
    const FILES: &'static Dir<'static> = &FILES;

    fn declare() {
        hydra_name_converter::declare();
    }

    fn build(container: &mut ContainerBuilder) -> Result<()> {
        pass::add(container)
    }

    fn configuration() -> std::result::Result<TreeBuilder, symfony_config::Error> {
        configuration::tree()
    }

    fn load(config: &PhpArray, services: &Services<'_>) -> Result<()> {
        let options = hide_documentation(config.clone());
        let formats = Formats::of(&options);
        parameters::copy(
            &mut services.container(),
            &options,
            &[("use_symfony_listeners", &["use_symfony_listeners"])],
        )?;
        load_common(services, &options, &formats)?;
        load_metadata(services, &options)?;
        features::load(services, &options, &formats)?;
        let mut container = services.container();
        autoconfiguration::register(&mut container);
        if !container.has("api_platform.state.item_provider") {
            container.set_alias(
                "api_platform.state.item_provider",
                "api_platform.state_provider.object",
            )?;
        }
        if container.get_parameter("kernel.debug")?.is_truthy() {
            add_stopwatch(&container)?;
        }
        Ok(())
    }

    fn prepend(services: &Services<'_>) -> Option<Result<()>> {
        let mut container = services.container();
        let enabled = || php_array!["enabled" => true];
        if container.has_extension("framework") {
            for section in ["serializer", "property_info"] {
                container.prepend_extension_config("framework", php_array![section => enabled()]);
            }
        }
        if container.has_extension("lexik_jwt_authentication") {
            container.prepend_extension_config(
                "lexik_jwt_authentication",
                php_array!["api_platform" => enabled()],
            );
        }
        Some(Ok(()))
    }
}

/// An application without documentation has no pages for it.
fn hide_documentation(mut options: PhpArray) -> PhpArray {
    if config::truthy(&options, "enable_docs") {
        return options;
    }
    let mut defaults = config::array(&options, "defaults");
    if !config::isset(&defaults, "hide_hydra_operation") {
        defaults.insert(HIDE_HYDRA, Value::Bool(true));
        options.insert("defaults", Value::Array(defaults));
    }
    for page in ["enable_swagger_ui", "enable_re_doc", "enable_scalar"] {
        options.insert(page, Value::Bool(false));
    }
    options
}

/// `registerCommonConfiguration()`.
fn load_common(services: &Services<'_>, options: &PhpArray, formats: &Formats) -> Result<()> {
    for file in [
        "state/state",
        "symfony/symfony",
        "api",
        "filter",
        "symfony/uid",
    ] {
        services.load(file)?;
    }
    {
        let mut container = services.container();
        if !container.has("serializer.normalizer.number") {
            container
                .register(
                    "serializer.normalizer.number",
                    Some("Symfony\\Component\\Serializer\\Normalizer\\NumberNormalizer"),
                )?
                .add_tag(
                    "serializer.normalizer",
                    php_array!["built_in" => true, "priority" => -915],
                );
        }
        let is_polymorphic =
            parameters::at_path(options, &["serializer", "discriminator_map"]).is_truthy();
        if !is_polymorphic {
            container.remove_definition("api_platform.serializer.subtype_resolver");
        }
        container.set_parameter(
            "api_platform.serializer.resource_polymorphism",
            is_polymorphic,
        )?;
        parameters::set_context(&mut container, options)?;
        for name in ["controller_operations", "controller_operation_resources"] {
            container.set_parameter(&format!("api_platform.{name}"), PhpArray::new())?;
        }
    }
    services.load("symfony/controller_operation")?;
    let files: &[&str] = if config::truthy(options, "use_symfony_listeners") {
        &["symfony/events"]
    } else {
        &["symfony/controller", "state/provider", "state/processor"]
    };
    for file in files {
        services.load(file)?;
    }
    services.load("state/parameter_provider")?;
    let mut container = services.container();
    parameters::set_common(&mut container, options, formats)?;
    for (alias, option) in [
        (
            "api_platform.path_segment_name_generator",
            "path_segment_name_generator",
        ),
        ("api_platform.inflector", "inflector"),
        ("api_platform.name_converter", "name_converter"),
    ] {
        if config::truthy(options, option) {
            let id = config::string(config::get(options, option));
            container.set_alias(alias, id.as_str())?;
        }
    }
    parameters::copy(
        &mut container,
        options,
        &[("asset_package", &["asset_package"])],
    )?;
    let defaults = config::array(options, "defaults");
    container.set_parameter(
        "api_platform.defaults",
        parameters::normalize_defaults(&defaults),
    )?;
    container.set_parameter(
        "api_platform.defaults.parameters",
        config::array(&defaults, "parameters"),
    )?;
    if container.get_parameter("kernel.debug")?.is_truthy() {
        container.remove_definition("api_platform.serializer.mapping.cache_class_metadata_factory");
    }
    Ok(())
}

/// `registerMetadataConfiguration()`.
fn load_metadata(services: &Services<'_>, options: &PhpArray) -> Result<()> {
    let files = ResourceFiles::find(&mut services.container(), options)?;
    services.container().set_parameter(
        "api_platform.class_name_resources",
        php_array![pass::ERROR, pass::VALIDATION_EXCEPTION],
    )?;
    for name in [
        "resource_name",
        "property_name",
        "php",
        "xml",
        "links",
        "property",
        "resource",
        "operation",
        "mutator",
    ] {
        services.load(&format!("metadata/{name}"))?;
    }
    if config::truthy(options, "enable_phpdoc_parser") {
        services.load("metadata/php_doc")?;
    }
    services.load("metadata/yaml")?;
    let container = services.container();
    for (format, files) in [("xml", files.xml), ("yaml", files.yaml)] {
        for kind in ["resource", "property"] {
            container
                .get_definition(&format!("api_platform.metadata.{kind}_extractor.{format}"))?
                .replace_argument(0, files.clone())?;
        }
    }
    container
        .get_definition("api_platform.metadata.resource_extractor.php_file")?
        .replace_argument(0, PhpArray::new())?;
    let polymorphism = container.get_parameter("api_platform.serializer.resource_polymorphism")?;
    if polymorphism.is_truthy() {
        return Ok(());
    }
    for (factory, index) in [("attributes", 4), ("concerns", 4), ("xml", 5), ("yaml", 5)] {
        let id = format!("api_platform.metadata.resource.metadata_collection_factory.{factory}");
        if container.has_definition(&id) {
            container
                .get_definition(&id)?
                .replace_argument(index, Value::Null)?;
        }
    }
    Ok(())
}

/// The services that the profiler measures.
const MEASURED: [&str; 8] = [
    "state_processor.add_link_header",
    "state_processor.respond",
    "state_processor.serialize",
    "state_processor.write",
    "state_provider.content_negotiation",
    "state_provider.deserialize",
    "state_provider.parameter",
    "state_provider.read",
];

/// `injectStopwatch()`.
fn add_stopwatch(container: &ContainerBuilder) -> Result<()> {
    for name in MEASURED {
        let id = format!("api_platform.{name}");
        if container.has_definition(&id) {
            let stopwatch = Reference::with_behavior("debug.stopwatch", InvalidBehavior::Ignore);
            container.get_definition(&id)?.add_method_call(
                "setStopwatch",
                php_array![stopwatch],
                false,
            )?;
        }
    }
    Ok(())
}

/// The name of an API key that `OpenAPI` permits.
fn is_key_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
}
