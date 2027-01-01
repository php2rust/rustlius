//! Port of stof/doctrine-extensions-bundle: behaviours of entities (slugs,
//! trees, times of a change and others) as listeners.
//!
//! Upstream: stof/doctrine-extensions-bundle

mod configuration;
mod listeners;
mod services;
pub mod tool;

use include_dir::{Dir, include_dir};
use package_bundle::pass::{Process, add_passes};
use package_bundle::{Package, PackageExtension, Services};
use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use symfony_config::definition::builder::TreeBuilder;
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::exception::{Error, Result};

const ALIAS: &str = "stof_doctrine_extensions";

const PASSES: [(&str, Process); 2] = [
    (
        "Stof\\DoctrineExtensionsBundle\\DependencyInjection\\Compiler\\ValidateExtensionConfigurationPass",
        validate_connections,
    ),
    (
        "Stof\\DoctrineExtensionsBundle\\DependencyInjection\\Compiler\\ReaderPass",
        choose_reader,
    ),
];

pub use services::register_classes;

/// The bundle of stof/doctrine-extensions-bundle.
#[derive(Debug)]
pub struct StofDoctrineExtensionsBundle;

static FILES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/bundle");

impl Package for StofDoctrineExtensionsBundle {
    const CLASS: &'static str = "Stof\\DoctrineExtensionsBundle\\StofDoctrineExtensionsBundle";
    const EXTENSION: &'static str =
        "Stof\\DoctrineExtensionsBundle\\DependencyInjection\\StofDoctrineExtensionsExtension";
    const PATH: &'static str = "stof/doctrine-extensions-bundle/src";
    const FILES: &'static Dir<'static> = &FILES;

    fn declare() {
        tool::declare();
    }

    fn build(container: &mut ContainerBuilder) -> Result<()> {
        add_passes(container, &PASSES)
    }

    fn configuration() -> std::result::Result<TreeBuilder, symfony_config::Error> {
        configuration::tree()
    }

    fn load(config: &PhpArray, services: &Services<'_>) -> Result<()> {
        services.load("tool")?;
        let mut loaded = Vec::new();
        for (option, tag) in listeners::DRIVERS {
            listeners::add(&config::array(config, option), tag, services, &mut loaded)?;
        }
        for name in [
            "default_locale",
            "translation_fallback",
            "persist_default_translation",
            "skip_translation_on_load",
        ] {
            services.container().set_parameter(
                &format!("{ALIAS}.{name}"),
                config::get(config, name).clone(),
            )?;
        }
        if loaded.iter().any(|name| name == "softdeleteable") {
            let option = config::array(config, "softdeleteable");
            services
                .container()
                .get_definition("stof_doctrine_extensions.listener.softdeleteable")?
                .replace_argument(0, config::get(&option, "handle_post_flush_event").clone())?;
        }
        if loaded.iter().any(|name| name == "uploadable") {
            configure_uploads(
                &config::array(config, "uploadable"),
                &mut services.container(),
            )?;
        }
        let mut container = services.container();
        let cache = format!("{ALIAS}.metadata_cache");
        if let Some(pool) = config::opt_string(config, "metadata_cache_pool") {
            container.set_alias(&cache, pool)?.set_public(false);
        } else {
            container
                .register(
                    &cache,
                    Some("Symfony\\Component\\Cache\\Adapter\\ArrayAdapter"),
                )?
                .set_public(false);
        }
        for (listener, class) in &config::array(config, "class") {
            let name = format!("{ALIAS}.listener.{}.class", config::key(listener));
            container.set_parameter(&name, class.clone())?;
        }
        Ok(())
    }
}

/// The parameters and the directory of uploaded files.
fn configure_uploads(config: &PhpArray, container: &mut ContainerBuilder) -> Result<()> {
    for (name, option) in [
        ("default_file_path", "default_file_path"),
        (
            "uploadable.default_file_info.class",
            "default_file_info_class",
        ),
        (
            "uploadable.validate_writable_directory",
            "validate_writable_directory",
        ),
    ] {
        container.set_parameter(
            &format!("{ALIAS}.{name}"),
            config::get(config, option).clone(),
        )?;
    }
    if config::truthy(config, "default_file_path") {
        container
            .get_definition("stof_doctrine_extensions.listener.uploadable")?
            .add_method_call(
                "setDefaultPath",
                php_array![config::get(config, "default_file_path").clone()],
                false,
            )?;
    }
    if config::truthy(config, "mime_type_guesser_class") {
        container.set_parameter(
            &format!("{ALIAS}.uploadable.mime_type_guesser.class"),
            config::get(config, "mime_type_guesser_class").clone(),
        )?;
    }
    Ok(())
}

/// `ValidateExtensionConfigurationPass`: each name must be a connection.
fn validate_connections(container: &mut ContainerBuilder) -> Result<()> {
    let configs = container.get_extension_config(ALIAS);
    let bag = container.get_parameter_bag().clone();
    let configs = bag.resolve_value(&Value::from(PhpArray::list(configs)), &[])?;
    let configs: Vec<_> = configs
        .as_array()
        .map_or_default(|configs| configs.values().cloned().collect());
    let config = PackageExtension::<StofDoctrineExtensionsBundle>::new().process(&configs)?;
    for (option, service, kind) in [
        ("orm", "doctrine.dbal.%s_connection", "DBAL connection"),
        (
            "mongodb",
            "doctrine_mongodb.odm.%s_document_manager",
            "document manager",
        ),
    ] {
        for (name, listeners) in &config::array(&config, option) {
            let name = config::key(name);
            let is_used = listeners
                .as_array()
                .is_some_and(|listeners| listeners.values().any(Value::is_truthy));
            if is_used && !container.has_definition(&service.replace("%s", &name)) {
                return Err(Error::invalid_argument(format!(
                    "Invalid {ALIAS} config: {kind} \"{name}\" not found"
                )));
            }
        }
    }
    Ok(())
}

/// `ReaderPass`: where the listeners read the attributes of entities.
fn choose_reader(container: &mut ContainerBuilder) -> Result<()> {
    const READER: &str = ".stof_doctrine_extensions.reader";
    if container.has("annotation_reader") {
        container
            .set_alias(READER, "annotation_reader")?
            .set_public(false);
    } else {
        container.register(READER, Some("Gedmo\\Mapping\\Driver\\AttributeReader"))?;
    }
    Ok(())
}
