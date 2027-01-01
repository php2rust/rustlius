//! The services of one storage.
//!
//! Upstream: league/flysystem-bundle
//! DependencyInjection/FlysystemExtension.php

use package_bundle::registry::reference;
use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::exception::{Error, Result};
use symfony_deprecation_contracts::trigger_deprecation;

use crate::adapter::Adapter;
use crate::{TAG, storage_tag};

/// The interfaces that a storage is autowired for.
const INTERFACES: [&str; 3] = [
    "League\\Flysystem\\FilesystemOperator",
    "League\\Flysystem\\FilesystemReader",
    "League\\Flysystem\\FilesystemWriter",
];

/// Adds the storage `name`.
pub fn add(container: &mut ContainerBuilder, name: &str, config: &PhpArray) -> Result<()> {
    let type_ = adapter_type(config)?;
    let adapter = Adapter::find(&type_)?;
    let visibility = config::opt_string(config, "directory_visibility");
    let id = match adapter {
        Some(adapter) => {
            let mut options = options(config, &type_);
            if config::isset(config, "adapter") {
                options = adapter
                    .resolve(options)
                    .map_err(|error| Error::invalid_argument(error.to_string()))?;
            }
            adapter.create(container, name, &options, visibility.as_deref())?
        }
        None => None,
    };
    let id = match id {
        Some(id) => id,
        None if adapter == Some(Adapter::Lazy) => return add_aliases(container, name),
        None => {
            let id = format!("flysystem.adapter.{name}");
            container.set_alias(&id, type_)?.set_public(false);
            id
        }
    };
    let id = if config::truthy(config, "read_only") {
        let read_only = format!("{id}.read_only");
        container
            .register(
                &read_only,
                Some("League\\Flysystem\\ReadOnly\\ReadOnlyFilesystemAdapter"),
            )?
            .set_public(false)
            .set_argument(0, reference(id));
        read_only
    } else {
        id
    };
    add_filesystem(container, name, &id, config)?;
    add_aliases(container, name)
}

/// `createStorageDefinition()`.
fn add_filesystem(
    container: &mut ContainerBuilder,
    name: &str,
    adapter: &str,
    config: &PhpArray,
) -> Result<()> {
    let urls = config::array(config, "public_url");
    let first = urls.values().next().cloned().unwrap_or(Value::Null);
    let public_url = if urls.len() > 1 {
        Value::from(urls)
    } else {
        first
    };
    let mut options = PhpArray::new();
    for option in [
        "visibility",
        "directory_visibility",
        "retain_visibility",
        "case_sensitive",
        "disable_asserts",
    ] {
        options.insert(option, config::get(config, option).clone());
    }
    options.insert("public_url", public_url);
    let service = |option: &str| {
        if config::truthy(config, option) {
            reference(config::string(config::get(config, option)))
        } else {
            Value::Null
        }
    };
    container
        .register(name, Some("League\\Flysystem\\Filesystem"))?
        .set_public(false)
        .set_arguments(php_array![
            reference(adapter),
            options,
            service("path_normalizer"),
            service("public_url_generator"),
            service("temporary_url_generator"),
        ])
        .add_tag(TAG, storage_tag(name));
    Ok(())
}

fn add_aliases(container: &mut ContainerBuilder, name: &str) -> Result<()> {
    for interface in INTERFACES {
        container
            .register_alias_for_argument(name, interface, Some(name), None)?
            .set_public(false);
    }
    Ok(())
}

/// `resolveAdapterType()`.
fn adapter_type(config: &PhpArray) -> Result<String> {
    if let Some(adapter) = config::opt_string(config, "adapter") {
        trigger_deprecation(
            b"league/flysystem-bundle",
            b"3.5",
            b"Using the legacy format with \"adapter\" and \"options\" keys is deprecated. Use the new discoverable format instead. See the documentation for details.",
        );
        return Ok(adapter);
    }
    Adapter::ALL
        .into_iter()
        .map(Adapter::name)
        .find(|name| config::isset(config, name))
        .map(str::to_owned)
        .or_else(|| config::opt_string(config, "service"))
        .ok_or_else(|| {
            Error::invalid_argument(
                "No adapter configured. Use either a registered adapter type or specify a \"service\" key for custom adapters.",
            )
        })
}

/// `resolveAdapterOptions()`.
fn options(config: &PhpArray, type_: &str) -> PhpArray {
    let options = config::array(config, "options");
    if options.is_empty() {
        config::array(config, type_)
    } else {
        options
    }
}
