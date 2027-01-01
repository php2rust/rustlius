//! The filter that hides the table of the migrations from the commands
//! that compare the schema.
//!
//! Upstream: doctrine/doctrine-migrations-bundle src/EventListener/SchemaFilterListener.php

use std::sync::atomic::{AtomicBool, Ordering};

use package_bundle::service::{Service, add_class, string_argument, text};
use symfony_dependency_injection::class_metadata::ClassRegistry;

const CLASS: &str = "Doctrine\\Bundle\\MigrationsBundle\\EventListener\\SchemaFilterListener";

/// `SchemaFilterListener`.
#[derive(Debug)]
pub struct SchemaFilterListener {
    table: String,
    enabled: AtomicBool,
}

impl SchemaFilterListener {
    /// Whether the commands see the table (or sequence) `asset`.
    pub fn shows(&self, asset: &str) -> bool {
        !self.enabled.load(Ordering::Relaxed) || asset != self.table
    }

    /// Hides the table of the migrations: a command that compares the
    /// schema starts.
    pub fn enable(&self) {
        self.enabled.store(true, Ordering::Relaxed);
    }
}

/// Gives the class of the filter its constructor.
pub(crate) fn register_class(classes: &mut ClassRegistry) {
    add_class(classes, CLASS, &[], |arguments| {
        let listener = SchemaFilterListener {
            table: string_argument(arguments, 0, "configurationTableName").unwrap_or_default(),
            enabled: AtomicBool::new(false),
        };
        Ok(Service::new(CLASS, listener)
            .with_methods(&["__invoke"], |listener, name, arguments| {
                let asset = arguments.first().map(text).unwrap_or_default();
                (name == "__invoke").then(|| Ok(listener.shows(&asset).into()))
            })
            .into_value())
    });
}
