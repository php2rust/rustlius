//! The configuration `doctrine_migrations`.
//!
//! Upstream: doctrine/doctrine-migrations-bundle
//! DependencyInjection/Configuration.php

use package_bundle::validation::is_no_string;
use php2rs_compatibility_tools::value::{PhpArray, Value};
use symfony_config::Error;
use symfony_config::definition::builder::TreeBuilder;
use symfony_dependency_injection::bundle_support::config;

/// `Configuration::VERSIONS_ORGANIZATION_*` of doctrine/migrations.
const ORGANIZATIONS: [(&str, &str); 2] =
    [("BY_YEAR", "year"), ("BY_YEAR_AND_MONTH", "year_and_month")];

/// `getConfigTreeBuilder()`.
pub fn tree() -> Result<TreeBuilder, Error> {
    let tree = TreeBuilder::new("doctrine_migrations")?;
    let root = tree
        .get_root_node()
        .fix_xml_config("migration", Some(b"migrations"))
        .fix_xml_config("migrations_path", Some(b"migrations_paths"))
        .children();
    root.boolean_node("enable_service_migrations")?
        .default_false()?;
    root.array_node("migrations_paths", None)?
        .default_value(PhpArray::new())?
        .use_attribute_as_key("namespace", true)
        .scalar_prototype()?;
    for (name, key, kind) in [
        ("services", "service", "services"),
        ("factories", "factory", "callables"),
    ] {
        let node = root
            .array_node(name, None)?
            .use_attribute_as_key(key, true)
            .default_value(PhpArray::new())?;
        node.validate()
            .if_true_with(has_other_namespace)
            .then_invalid(format!(
                "Valid {kind} for the DoctrineMigrationsBundle must be in the \"Doctrine\\Migrations\" namespace."
            ))
            .end()?;
        node.scalar_prototype()?;
    }
    let table = root
        .array_node("storage", None)?
        .add_defaults_if_not_set()
        .children()
        .array_node("table_storage", None)?
        .add_defaults_if_not_set()
        .children();
    table
        .scalar_node("table_name")?
        .default_null()?
        .cannot_be_empty()?;
    for name in [
        "version_column_name",
        "version_column_length",
        "executed_at_column_name",
        "execution_time_column_name",
    ] {
        table.scalar_node(name)?.default_null()?;
    }
    root.array_node("migrations", None)?
        .default_value(PhpArray::new())?
        .scalar_prototype()?;
    root.scalar_node("connection")?.default_null()?;
    root.scalar_node("em")?.default_null()?;
    root.scalar_node("all_or_nothing")?.default_value(false)?;
    root.scalar_node("check_database_platform")?
        .default_value(true)?;
    root.scalar_node("custom_template")?.default_null()?;
    let organize = root
        .scalar_node("organize_migrations")?
        .default_value(false)?;
    organize
        .validate()
        .if_true_with(|mode| *mode != Value::Bool(false) && organization(mode).is_none())
        .then_invalid("Invalid organize migrations mode value %s")
        .end()?;
    organize
        .validate()
        .if_string()
        .then(|mode| Ok(organization(&mode).map_or(Value::Null, Value::from)))
        .end()?;
    root.boolean_node("enable_profiler")?.default_false()?;
    root.boolean_node("transactional")?.default_true()?;
    Ok(tree)
}

/// A name that is not in the namespace of doctrine/migrations.
fn has_other_namespace(services: &Value) -> bool {
    services.as_array().is_some_and(|services| {
        services
            .keys()
            .any(|name| !config::key(name).starts_with("Doctrine\\Migrations\\"))
    })
}

/// The value of the constant that `mode` names.
fn organization(mode: &Value) -> Option<&'static str> {
    if is_no_string(mode) {
        return None;
    }
    let mode = config::string(mode).to_ascii_uppercase();
    ORGANIZATIONS
        .iter()
        .find(|(name, _)| *name == mode)
        .map(|(_, value)| *value)
}
