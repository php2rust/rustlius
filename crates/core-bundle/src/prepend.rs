//! What the bundle gives to the configuration of other bundles.
//!
//! Upstream: sylius/core-bundle DependencyInjection/SyliusCoreExtension.php

use package_bundle::PackageExtension;
use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::exception::Result;

use crate::{ALIAS, SyliusCoreBundle};

/// The extensions that take the database driver of the shop.
const WITH_DRIVER: [&str; 17] = [
    "sylius_addressing",
    "sylius_attribute",
    "sylius_channel",
    "sylius_currency",
    "sylius_customer",
    "sylius_inventory",
    "sylius_locale",
    "sylius_order",
    "sylius_payment",
    "sylius_product",
    "sylius_promotion",
    "sylius_review",
    "sylius_shipping",
    "sylius_taxation",
    "sylius_taxonomy",
    "sylius_user",
    "sylius_variation",
];

/// The migrations of a bundle (`PrependDoctrineMigrationsTrait`).
#[derive(Clone, Copy, Debug)]
pub struct Migrations {
    /// The namespace of their classes.
    pub namespace: &'static str,
    /// The directory with their files.
    pub directory: &'static str,
    /// The namespaces of the migrations that run before.
    pub after: &'static [&'static str],
}

/// `SyliusCoreExtension::prepend()`.
pub(crate) fn prepend(container: &mut ContainerBuilder) -> Result<()> {
    let configs = container.get_extension_config(ALIAS);
    let config = PackageExtension::<SyliusCoreBundle>::new().process(&configs)?;
    let driver = config::get(&config, "driver").clone();
    for extension in WITH_DRIVER {
        if container.has_extension(extension) {
            container.prepend_extension_config(extension, php_array!["driver" => driver.clone()]);
        }
    }
    prepend_migrations(
        container,
        Migrations {
            namespace: "Sylius\\Bundle\\CoreBundle\\Migrations",
            directory: "@SyliusCoreBundle/Migrations",
            after: &[],
        },
    )?;
    if container.has_extension("doctrine") {
        container.prepend_extension_config("doctrine", identity_generation());
    }
    container.prepend_extension_config(
        "framework",
        php_array!["property_info" => php_array!["with_constructor_extractor" => false]],
    );
    Ok(())
}

/// PostgreSQL gets the identifiers from sequences.
fn identity_generation() -> PhpArray {
    /// `ClassMetadata::GENERATOR_TYPE_SEQUENCE`.
    const SEQUENCE: i64 = 2;
    php_array!["orm" => php_array![
        "identity_generation_preferences" => php_array![
            "Doctrine\\DBAL\\Platforms\\PostgreSQLPlatform" => SEQUENCE,
        ],
    ]]
}

/// Adds the migrations of a bundle to those of the application.
pub fn prepend_migrations(container: &mut ContainerBuilder, migrations: Migrations) -> Result<()> {
    const ENABLED: &str = "sylius_core.prepend_doctrine_migrations";
    if !container.has_extension("doctrine_migrations")
        || !container.has_extension("sylius_labs_doctrine_migrations_extra")
    {
        return Ok(());
    }
    if container.has_parameter(ENABLED)
        && !config::truthy(
            &php_array!["enabled" => container.get_parameter(ENABLED)?],
            "enabled",
        )
    {
        return Ok(());
    }
    let configs = container.get_extension_config("doctrine_migrations");
    let last = configs.last().and_then(Value::as_array);
    let mut paths = last.map_or_else(PhpArray::new, |last| {
        config::array(last, "migrations_paths")
    });
    paths.insert(migrations.namespace, Value::from(migrations.directory));
    container.prepend_extension_config(
        "doctrine_migrations",
        php_array!["migrations_paths" => paths],
    );
    let after = PhpArray::list(migrations.after.iter().map(|name| Value::from(*name)));
    let mut namespaces = PhpArray::new();
    namespaces.insert(migrations.namespace, Value::from(after));
    container.prepend_extension_config(
        "sylius_labs_doctrine_migrations_extra",
        php_array!["migrations" => namespaces],
    );
    Ok(())
}
