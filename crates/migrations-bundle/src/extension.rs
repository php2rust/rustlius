//! The services of the bundle.
//!
//! Upstream: doctrine/doctrine-migrations-bundle
//! DependencyInjection/DoctrineMigrationsExtension.php

use package_bundle::Services;
use package_bundle::registry::reference;
use php2rs_compatibility_tools::value::{Key, PhpArray, Value, php_array};
use symfony_dependency_injection::argument::ServiceClosureArgument;
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::definition::Definition;
use symfony_dependency_injection::exception::{Error, Result};

const REPOSITORY: &str = "Doctrine\\Migrations\\MigrationsRepository";
const FACTORY: &str = "Doctrine\\Migrations\\Version\\MigrationFactory";
const STORAGE: &str = "Doctrine\\Migrations\\Metadata\\Storage\\MetadataStorage";
const TABLE_STORAGE: &str = "doctrine.migrations.storage.table_storage";

/// `load()`.
pub fn load(config: &PhpArray, services: &Services<'_>) -> Result<()> {
    services.load("services")?;
    let mut container = services.container();
    let mut given = config::array(config, "services");
    if config::truthy(config, "enable_service_migrations") {
        container
            .register_for_autoconfiguration("Doctrine\\Migrations\\AbstractMigration")
            .add_tag("doctrine_migrations.migration", PhpArray::new());
        if !config::isset(&given, REPOSITORY) {
            given.insert(
                REPOSITORY,
                Value::from("doctrine.migrations.service_migrations_repository"),
            );
        }
    } else {
        for id in ["service_migrations_repository", "connection", "logger"] {
            container.remove_definition(&format!("doctrine.migrations.{id}"));
        }
    }
    configure(config, &mut container)?;
    if config::truthy(config, "enable_profiler") {
        register_collector(&mut container)?;
    }
    container
        .get_definition("doctrine.migrations.configuration")?
        .add_method_call(
            "setTransactional",
            php_array![config::get(config, "transactional").clone()],
            false,
        )?;
    if !config::isset(&given, FACTORY) {
        given.insert(
            FACTORY,
            Value::from("doctrine.migrations.migrations_factory"),
        );
    }
    add_dependencies(&given, config, &container)?;
    if config::isset(&given, STORAGE) {
        container.remove_definition("doctrine_migrations.schema_filter_listener");
    } else {
        let storage = config::array(&config::array(config, "storage"), "table_storage");
        add_table_storage(&storage, &mut container)?;
    }
    if config::isset(config, "em") && config::isset(config, "connection") {
        return Err(Error::invalid_argument(
            "You cannot specify both \"connection\" and \"em\" in the DoctrineMigrationsBundle configurations.",
        ));
    }
    for (name, option) in [
        ("preferred_em", "em"),
        ("preferred_connection", "connection"),
    ] {
        container.set_parameter(
            &format!("doctrine.migrations.{name}"),
            config::get(config, option).clone(),
        )?;
    }
    container.remove_definition("doctrine.migrations.container_aware_migrations_factory");
    Ok(())
}

/// The calls of the service `doctrine.migrations.configuration`.
fn configure(config: &PhpArray, container: &mut ContainerBuilder) -> Result<()> {
    let configuration = container.get_definition("doctrine.migrations.configuration")?;
    for (namespace, path) in &config::array(config, "migrations_paths") {
        let path = bundle_path(&config::string(path), container)?;
        configuration.add_method_call(
            "addMigrationsDirectory",
            php_array![config::key(namespace), path],
            false,
        )?;
    }
    for class in config::array(config, "migrations").values() {
        configuration.add_method_call("addMigrationClass", php_array![class.clone()], false)?;
    }
    let organize = config::get(config, "organize_migrations");
    if *organize != Value::Bool(false) {
        configuration.add_method_call(
            "setMigrationOrganization",
            php_array![organize.clone()],
            false,
        )?;
    }
    if config::isset(config, "custom_template") {
        let template = config::get(config, "custom_template").clone();
        configuration.add_method_call("setCustomTemplate", php_array![template], false)?;
    }
    for (method, option) in [
        ("setAllOrNothing", "all_or_nothing"),
        ("setCheckDatabasePlatform", "check_database_platform"),
    ] {
        let value = config::get(config, option).clone();
        configuration.add_method_call(method, php_array![value], false)?;
    }
    Ok(())
}

/// The services that replace those of doctrine/migrations.
fn add_dependencies(
    services: &PhpArray,
    config: &PhpArray,
    container: &ContainerBuilder,
) -> Result<()> {
    let factory = container.get_definition("doctrine.migrations.dependency_factory")?;
    for (name, id) in services {
        let service = ServiceClosureArgument::new(reference(config::string(id))).to_value();
        factory.add_method_call(
            "setDefinition",
            php_array![config::key(name), service],
            false,
        )?;
    }
    for (name, id) in &config::array(config, "factories") {
        factory.add_method_call(
            "setDefinition",
            php_array![config::key(name), reference(config::string(id))],
            false,
        )?;
    }
    Ok(())
}

/// The table that keeps which migrations ran.
fn add_table_storage(config: &PhpArray, container: &mut ContainerBuilder) -> Result<()> {
    let filter = container.get_definition("doctrine_migrations.schema_filter_listener")?;
    let storage = Definition::new(
        Some("Doctrine\\Migrations\\Metadata\\Storage\\TableMetadataStorageConfiguration"),
        PhpArray::new(),
    );
    container.set_definition(TABLE_STORAGE, storage.clone())?;
    container.set_alias("doctrine.migrations.metadata_storage", TABLE_STORAGE)?;
    let table = config::opt_string(config, "table_name");
    filter.add_argument(table.unwrap_or_else(|| "doctrine_migration_versions".to_owned()));
    for (method, option) in [
        ("setTableName", "table_name"),
        ("setVersionColumnName", "version_column_name"),
        ("setVersionColumnLength", "version_column_length"),
        ("setExecutedAtColumnName", "executed_at_column_name"),
        ("setExecutionTimeColumnName", "execution_time_column_name"),
    ] {
        if config::isset(config, option) {
            let value = config::get(config, option).clone();
            storage.add_method_call(method, php_array![value], false)?;
        }
    }
    container
        .get_definition("doctrine.migrations.configuration")?
        .add_method_call(
            "setMetadataStorageConfiguration",
            php_array![reference(TABLE_STORAGE)],
            false,
        )?;
    if container.has_parameter("doctrine.connections") {
        let connections = container.get_parameter("doctrine.connections")?;
        for name in connections.as_array().into_iter().flat_map(PhpArray::keys) {
            filter.add_tag(
                "doctrine.dbal.schema_filter",
                php_array!["connection" => Value::from(name.clone())],
            );
        }
    }
    Ok(())
}

/// A path that starts with `@SomeBundle` is in the directory of it.
fn bundle_path(path: &str, container: &ContainerBuilder) -> Result<String> {
    let Some(rest) = path.strip_prefix('@') else {
        return Ok(path.to_owned());
    };
    let (name, rest) = rest
        .find('/')
        .map_or((rest, ""), |slash| rest.split_at(slash));
    let bundles = container.get_parameter("kernel.bundles_metadata")?;
    let bundles = bundles.as_array().cloned().unwrap_or_default();
    let Some(bundle) = bundles.get(&Key::from(name)).and_then(Value::as_array) else {
        let names: Vec<_> = bundles.keys().map(config::key).collect();
        return Err(Error::runtime(format!(
            "The bundle \"{name}\" has not been registered, available bundles: {}",
            names.join(", ")
        )));
    };
    Ok(config::string(config::get(bundle, "path")) + rest)
}

/// The page of the profiler.
fn register_collector(container: &mut ContainerBuilder) -> Result<()> {
    const FLATTENER: &str = "doctrine_migrations.migrations_flattener";
    container.register(
        FLATTENER,
        Some("Doctrine\\Bundle\\MigrationsBundle\\Collector\\MigrationsFlattener"),
    )?;
    container
        .register(
            "doctrine_migrations.migrations_collector",
            Some("Doctrine\\Bundle\\MigrationsBundle\\Collector\\MigrationsCollector"),
        )?
        .set_arguments(php_array![
            reference("doctrine.migrations.dependency_factory"),
            reference(FLATTENER)
        ])
        .add_tag(
            "data_collector",
            php_array![
                "template" => "@DoctrineMigrations/Collector/migrations.html.twig",
                "id" => "doctrine_migrations",
                "priority" => "249",
            ],
        );
    Ok(())
}
