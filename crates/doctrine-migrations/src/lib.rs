//! Port of `doctrine/migrations`: versions of the tables of a database, with
//! commands that make, run and list them.
//!
//! The difference to PHP: a migration is an SQL file and not a class. See
//! [`migration`] for its form, and [`code`] for the few that need Rust code. The table with the versions that were run is
//! that of PHP, with the same names, so a database can change between the two.

mod blocking;
pub mod code;
pub mod command;
pub mod comparator;
mod condition;
pub mod event;
mod exception;
mod generator;
pub mod migration;
mod migrator;
pub mod plan;
mod storage;

use std::pin::Pin;
use std::sync::Arc;
use std::{env, fmt};

use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_doctrine_dbal::Connection;
use php2rs_doctrine_dbal::schema::Schema;
use php2rs_doctrine_event_manager::EventManagerInterface;

use crate::comparator::{AlphabeticalComparator, Comparator};
pub use crate::storage::TableConfiguration;

/// What a function of the port gives.
pub type Result<T> = std::result::Result<T, Thrown>;

/// Makes the schema that the application needs: that of its entities.
pub type SchemaProvider = Arc<dyn Fn() -> SchemaFuture + Send + Sync>;

/// The schema, when the connection has given what it needs.
pub type SchemaFuture = Pin<Box<dyn Future<Output = Result<Schema>>>>;

/// `Configuration`: where the migrations are, and what the table is.
#[derive(Clone)]
pub struct Configuration {
    /// `migrations_paths`: the folders with the SQL files, after their
    /// namespaces. A namespace is the first part of the names of the
    /// versions, such as `DoctrineMigrations`. New migrations go to the first.
    pub folders: Vec<(String, String)>,
    /// The table with the versions that were run.
    pub table: TableConfiguration,
    /// `all_or_nothing`: whether one transaction has all migrations.
    pub all_or_nothing: bool,
    /// The order of the versions.
    pub comparator: Arc<dyn Comparator>,
    /// Gives the environment variables to the conditions of the files.
    pub environment: Environment,
    /// The service `MigrationFactory`, for the code of migrations.
    pub factory: Option<ObjectFactory>,
}

/// `createVersion()`: gives the object of a version, or null when no class has
/// its name.
pub type ObjectFactory = Arc<dyn Fn(&str) -> Result<Value> + Send + Sync>;

/// Gives the value of an environment variable.
pub type Environment = Arc<dyn Fn(&str) -> Option<String> + Send + Sync>;

impl fmt::Debug for Configuration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Configuration")
            .field("folders", &self.folders)
            .field("table", &self.table)
            .field("comparator", &self.comparator)
            .finish_non_exhaustive()
    }
}

impl Configuration {
    /// The configuration that the bundle has when it gives only the paths.
    pub fn new(folders: Vec<(String, String)>) -> Self {
        Self {
            folders,
            table: TableConfiguration::default(),
            all_or_nothing: false,
            comparator: Arc::new(AlphabeticalComparator),
            environment: Arc::new(|name| env::var(name).ok()),
            factory: None,
        }
    }
}

/// `DependencyFactory`: what all commands use.
#[derive(Clone)]
pub struct Migrations {
    pub(crate) connection: Arc<Connection>,
    pub(crate) configuration: Configuration,
    pub(crate) schema: SchemaProvider,
    pub(crate) events: Option<Arc<dyn EventManagerInterface>>,
}

impl Migrations {
    pub const fn new(
        connection: Arc<Connection>,
        configuration: Configuration,
        schema: SchemaProvider,
    ) -> Self {
        Self {
            connection,
            configuration,
            schema,
            events: None,
        }
    }

    /// The manager whose listeners get the events of [`event`].
    #[must_use]
    pub fn with_events(mut self, events: Arc<dyn EventManagerInterface>) -> Self {
        self.events = Some(events);
        self
    }
}

impl fmt::Debug for Migrations {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Migrations")
            .field("configuration", &self.configuration)
            .finish_non_exhaustive()
    }
}
