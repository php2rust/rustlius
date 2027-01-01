//! Port of `Events.php`, `Event/MigrationsEventArgs.php` and
//! `Event/MigrationsVersionEventArgs.php`: what the listeners of the
//! application get while migrations run.
//!
//! Upstream: doctrine/migrations src/Events.php

use std::sync::Arc;

use php2rs_doctrine_event_manager::{EventArgs, EventManagerInterface};
use php2rs_doctrine_orm::event::listener_error;
use php2rs_doctrine_orm::run_now::run_now;

use crate::plan::Direction;
use crate::storage::{Duration, Outcome};
use crate::{Migrations, Result};

/// Before the first migration of a plan; with [`MigrationsEventArgs`].
pub const MIGRATING: &str = "onMigrationsMigrating";
/// After the last migration of a plan; with [`MigrationsEventArgs`].
pub const MIGRATED: &str = "onMigrationsMigrated";
/// Before a migration; with [`MigrationsVersionEventArgs`].
pub const VERSION_EXECUTING: &str = "onMigrationsVersionExecuting";
/// After a migration; with [`MigrationsVersionEventArgs`].
pub const VERSION_EXECUTED: &str = "onMigrationsVersionExecuted";
/// After a migration that did not run, also when it has an error; with
/// [`MigrationsVersionEventArgs`].
pub const VERSION_SKIPPED: &str = "onMigrationsVersionSkipped";

/// The plan that runs.
#[derive(Clone, Debug)]
pub struct MigrationsEventArgs {
    pub versions: Vec<String>,
    pub direction: Direction,
    pub is_dry_run: bool,
}

impl EventArgs for MigrationsEventArgs {}

/// The migration that runs.
#[derive(Debug)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "two answers of the class that do not depend on each other"
)]
pub struct MigrationsVersionEventArgs {
    pub(crate) migrations: Migrations,
    pub version: String,
    pub direction: Direction,
    pub is_dry_run: bool,
    /// `isSkipped()` of the result: the migration is not for this database.
    pub is_skipped: bool,
}

impl EventArgs for MigrationsVersionEventArgs {}

impl MigrationsVersionEventArgs {
    /// `complete()` of the storage, with the result of this migration: the
    /// database has the version from now on.
    ///
    /// # Errors
    ///
    /// Those of the database.
    pub fn complete(&self) -> Result<()> {
        run_now(self.migrations.storage().complete(&Outcome {
            version: &self.version,
            direction: self.direction,
            duration: Duration::Unknown,
        }))
    }
}

/// Calls the listeners of an event.
pub(crate) fn dispatch(
    events: Option<&Arc<dyn EventManagerInterface>>,
    name: &str,
    args: &dyn EventArgs,
) -> Result<()> {
    events.map_or(Ok(()), |events| {
        events
            .dispatch_event(name, Some(args))
            .map_err(listener_error)
    })
}
