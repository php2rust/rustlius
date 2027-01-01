//! The listeners and their events.
//!
//! Upstream: stof/doctrine-extensions-bundle
//! DependencyInjection/StofDoctrineExtensionsExtension.php

use package_bundle::Services;
use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::exception::Result;

/// The option of each database library and the tag of its listeners.
pub const DRIVERS: [(&str, &str); 2] = [
    ("orm", "doctrine.event_listener"),
    ("mongodb", "doctrine_mongodb.odm.event_listener"),
];

/// The events of the listener `name`.
fn events(name: &str) -> &'static [&'static str] {
    match name {
        "blameable" | "ip_traceable" | "sluggable" | "timestampable" => {
            &["prePersist", "onFlush", "loadClassMetadata"]
        }
        "loggable" => &["loadClassMetadata", "onFlush", "postPersist"],
        "reference_integrity" => &["loadClassMetadata", "preRemove"],
        "softdeleteable" => &["loadClassMetadata", "onFlush", "postFlush"],
        "sortable" => &[
            "onFlush",
            "loadClassMetadata",
            "prePersist",
            "postPersist",
            "preUpdate",
            "postRemove",
            "postFlush",
        ],
        "translatable" => &[
            "postLoad",
            "postPersist",
            "preFlush",
            "onFlush",
            "loadClassMetadata",
        ],
        "tree" => &[
            "prePersist",
            "preRemove",
            "preUpdate",
            "onFlush",
            "loadClassMetadata",
            "postPersist",
            "postUpdate",
            "postRemove",
        ],
        "uploadable" => &["loadClassMetadata", "preFlush", "onFlush", "postFlush"],
        _ => &[],
    }
}

/// The priority of the listener `name`, when it has one.
fn priority(name: &str) -> Option<i64> {
    match name {
        "translatable" => Some(-10),
        "loggable" => Some(5),
        "uploadable" => Some(-5),
        _ => None,
    }
}

/// `processObjectManagerConfigurations()`: the listeners of each
/// connection in `configs` get `tag` for their events.
pub fn add(
    configs: &PhpArray,
    tag: &str,
    services: &Services<'_>,
    loaded: &mut Vec<String>,
) -> Result<()> {
    for (connection, listeners) in configs {
        let Some(listeners) = listeners.as_array() else {
            continue;
        };
        for (name, enabled) in listeners {
            if !enabled.is_truthy() {
                continue;
            }
            let name = config::key(name);
            if !loaded.contains(&name) {
                services.load(&name)?;
                loaded.push(name.clone());
            }
            let mut attributes = php_array!["connection" => config::key(connection)];
            if let Some(priority) = priority(&name) {
                attributes.insert("priority", Value::from(priority));
            }
            let listener = services
                .container()
                .get_definition(&format!("stof_doctrine_extensions.listener.{name}"))?;
            for event in events(&name) {
                attributes.insert("event", Value::from(*event));
                listener.add_tag(tag, attributes.clone());
            }
        }
    }
    Ok(())
}
