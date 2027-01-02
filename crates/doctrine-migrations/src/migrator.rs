//! Port of `DbalMigrator.php`, `Version/DbalExecutor.php` and
//! `FileQueryWriter.php`: runs the migrations of a plan.

#![expect(
    clippy::future_not_send,
    reason = "the schema manager and the platforms of DBAL are not `Send`"
)]

use std::fs;
use std::path::Path;
use std::time::Instant;

use php2rs_compatibility_tools::date::DateTimeImmutable;
use php2rs_compatibility_tools::value::{PhpArray, Thrown};
use php2rs_doctrine_dbal::schema::Schema;
use php2rs_doctrine_dbal::{Exception, ParameterTypes};
use symfony_console::formatter::output_formatter::OutputFormatter;
use symfony_console::output::output::{
    OutputInterface, VERBOSITY_NORMAL, VERBOSITY_VERBOSE, VERBOSITY_VERY_VERBOSE,
};

use crate::code::is_skip;
use crate::event::{self, MigrationsEventArgs, MigrationsVersionEventArgs, dispatch};
use crate::exception::{dbal, runtime};
use crate::migration::Migration;
use crate::plan::{Direction, Plan};
use crate::storage::{Duration, Outcome, Storage};
use crate::{Migrations, Result};

/// `MigratorConfiguration`.
#[derive(Clone, Copy, Debug)]
pub struct Options {
    pub mode: Mode,
    /// `--query-time`.
    pub time_queries: bool,
}

/// How the plan runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Shows the statements and does not run them.
    DryRun,
    /// One transaction for each migration.
    Each,
    /// One transaction for all migrations.
    AllOrNothing,
}

/// The statements of a version.
pub type Statements = Vec<(String, Vec<String>)>;

/// The levels of the log, as `DoctrineCommand` shows them.
#[derive(Clone, Copy, Debug)]
pub enum Level {
    Error,
    Warning,
    Notice,
    Info,
    Debug,
}

/// `ConsoleLogger::log()`.
pub fn log(output: &mut dyn OutputInterface, level: Level, message: &str) -> Result<()> {
    let (name, format, verbosity) = match level {
        Level::Error => ("error", "error", VERBOSITY_NORMAL),
        Level::Warning => ("warning", "info", VERBOSITY_NORMAL),
        Level::Notice => ("notice", "info", VERBOSITY_NORMAL),
        Level::Info => ("info", "info", VERBOSITY_VERBOSE),
        Level::Debug => ("debug", "info", VERBOSITY_VERY_VERBOSE),
    };
    let message = OutputFormatter::escape_trailing_backslash(message);
    let line = format!("<{format}>[{name}] {message}</{format}>");
    if output.get_verbosity() < verbosity {
        return Ok(());
    }
    let written = if matches!(level, Level::Error)
        && output.has_error_output()
        && let Some(errors) = output.get_error_output()
    {
        errors.writeln(&line)
    } else {
        output.writeln(&line)
    };
    written.map_err(symfony_console::exception::ConsoleError::into_thrown)
}

/// Ends or cancels a transaction. MySQL ends it before a statement that
/// changes a table, and then there is nothing to do. In the transaction for
/// all migrations, that of a migration is a savepoint.
fn ended(result: std::result::Result<(), Exception>) -> Result<()> {
    // DBAL puts its own text before that of the driver.
    let is_ended = |error: &Exception| {
        let message = error.message().to_string_lossy();
        message.ends_with("There is no active transaction")
            || (message.contains("SAVEPOINT") && message.ends_with("does not exist"))
    };
    match result {
        Err(error) if !is_ended(&error) => Err(dbal(&error)),
        _ => Ok(()),
    }
}

/// What a migration did.
enum Done {
    Ran(Vec<String>),
    /// `SkipMigration`, with its reason and the state of the migration.
    Skipped(String, &'static str),
}

struct Migrator<'a> {
    migrations: &'a Migrations,
    storage: Storage<'a>,
    options: Options,
    output: &'a mut dyn OutputInterface,
    /// The tables after the migrations of a dry run, which the next one sees.
    schema: Option<Schema>,
}

impl Migrator<'_> {
    /// `executeResult()`, or the output of the statements for a dry run.
    async fn run(&mut self, statements: &[String]) -> Result<()> {
        let level = if self.options.time_queries {
            Level::Notice
        } else {
            Level::Debug
        };
        for statement in statements {
            log(self.output, level, &format!("{statement} "))?;
            if self.options.mode == Mode::DryRun {
                continue;
            }
            let start = Instant::now();
            let (parameters, types) = (PhpArray::new(), ParameterTypes::new());
            let connection = self.storage.connection;
            let done = connection.execute_query(statement, &parameters, &types);
            done.await.map_err(|error| dbal(&error))?;
            if self.options.time_queries {
                let time = milliseconds(start);
                log(self.output, Level::Notice, &format!("Query took {time}ms"))?;
            }
        }
        Ok(())
    }

    /// `executeMigration()`: gives the statements.
    async fn migrate(&mut self, migration: &Migration, up: Direction) -> Result<Done> {
        let start = Instant::now();
        if let Some(reason) = migration.reason_to_skip(self.migrations).await? {
            return Ok(Done::Skipped(reason, "Pre-Checks"));
        }
        let version = &migration.version;
        let (verb, participle) = match up {
            Direction::Up => ("migrating", "migrated"),
            Direction::Down => ("reverting", "reverted"),
        };
        let description = match migration.description.as_str() {
            "" => String::new(),
            description => format!(" ({description})"),
        };
        let header = format!("++ {verb} {version}{description}");
        log(self.output, Level::Info, &header)?;
        let schema = self.schema.clone();
        let (mut statements, schema) = match migration.statements(self.migrations, up, schema).await
        {
            Err(error) if is_skip(&error) => {
                let reason = error.message.to_string_lossy().into_owned();
                return Ok(Done::Skipped(reason, "Execution"));
            }
            statements => statements?,
        };
        if self.options.mode == Mode::DryRun {
            self.schema = schema;
        }
        if statements.is_empty() {
            let message = format!(
                "Migration {version} was executed but did not result in any SQL statements."
            );
            log(self.output, Level::Warning, &message)?;
        }
        self.run(&statements).await?;
        if self.options.mode != Mode::DryRun {
            self.run_after(&migration.steps(up).after).await?;
        }
        let time = milliseconds(start);
        let message = format!("Migration {version} {participle} (took {time}ms)");
        log(self.output, Level::Info, &message)?;
        let outcome = Outcome {
            version,
            direction: up,
            duration: Duration::Milliseconds(
                i64::try_from(start.elapsed().as_millis()).unwrap_or(i64::MAX),
            ),
        };
        if self.options.mode == Mode::DryRun {
            statements.extend(self.storage.sql(&outcome).await?);
        } else {
            self.storage.complete(&outcome).await?;
        }
        Ok(Done::Ran(statements))
    }

    /// `postUp()` and `postDown()`.
    async fn run_after(&self, statements: &[String]) -> Result<()> {
        let (parameters, types) = (PhpArray::new(), ParameterTypes::new());
        for statement in statements {
            let connection = self.storage.connection;
            let done = connection.execute_statement(statement, &parameters, &types);
            done.await.map_err(|error| dbal(&error))?;
        }
        Ok(())
    }

    /// `DbalExecutor::execute()`: a migration in its transaction.
    async fn execute(&mut self, migration: &Migration, up: Direction) -> Result<Vec<String>> {
        let connection = self.storage.connection;
        self.dispatch(event::VERSION_EXECUTING, migration, up, false)?;
        if migration.transactional {
            let begun = connection.begin_transaction().await;
            begun.map_err(|error| dbal(&error))?;
        }
        let result = self.migrate(migration, up).await;
        if migration.transactional {
            ended(match result {
                Ok(Done::Ran(_)) => connection.commit().await,
                Ok(Done::Skipped(..)) | Err(_) => connection.roll_back().await,
            })?;
        }
        if let Err(error) = &result {
            let message = format!(
                "Migration {} failed during Execution. Error: \"{}\"",
                migration.version,
                error.message.to_string_lossy()
            );
            log(self.output, Level::Error, &message)?;
            self.dispatch(event::VERSION_SKIPPED, migration, up, false)?;
        }
        match result? {
            Done::Ran(statements) => {
                self.dispatch(event::VERSION_EXECUTED, migration, up, false)?;
                Ok(statements)
            }
            Done::Skipped(reason, state) => {
                let message = format!(
                    "Migration {} skipped during {state}. Reason: \"{reason}\"",
                    migration.version
                );
                log(self.output, Level::Notice, &message)?;
                self.dispatch(event::VERSION_SKIPPED, migration, up, true)?;
                Ok(Vec::new())
            }
        }
    }

    /// `dispatchVersionEvent()`.
    fn dispatch(
        &self,
        name: &str,
        migration: &Migration,
        direction: Direction,
        is_skipped: bool,
    ) -> Result<()> {
        let args = MigrationsVersionEventArgs {
            migrations: self.migrations.clone(),
            version: migration.version.clone(),
            direction,
            is_dry_run: self.options.mode == Mode::DryRun,
            is_skipped,
        };
        dispatch(self.migrations.events.as_ref(), name, &args)
    }

    /// The plan, between its two events.
    async fn execute_all(&mut self, plan: &Plan<'_>) -> Result<Statements> {
        let versions = plan.migrations.iter();
        let args = MigrationsEventArgs {
            versions: versions.map(|each| each.version.clone()).collect(),
            direction: plan.direction,
            is_dry_run: self.options.mode == Mode::DryRun,
        };
        let events = self.migrations.events.as_ref();
        dispatch(events, event::MIGRATING, &args)?;
        let mut all = Vec::new();
        for migration in &plan.migrations {
            let statements = self.execute(migration, plan.direction).await?;
            all.push((migration.version.clone(), statements));
        }
        dispatch(events, event::MIGRATED, &args)?;
        Ok(all)
    }
}

fn milliseconds(start: Instant) -> String {
    format!("{:.1}", start.elapsed().as_secs_f64() * 1000.0)
}

/// `migrationIsNotTransactional()`.
fn conflict(migration: &Migration) -> Thrown {
    let class = "Doctrine\\Migrations\\Exception\\MigrationConfigurationConflict";
    let message = format!(
        "Context: attempting to execute migrations with all-or-nothing enabled\n\
         Problem: migration {} is marked as non-transactional\n\
         Solution: disable all-or-nothing in configuration or by command-line option, or enable transactions for all migrations",
        migration.version
    );
    Thrown::new(class, message, 0)
}

/// Runs a plan, and gives the statements of each version.
pub async fn migrate(
    migrations: &Migrations,
    plan: &Plan<'_>,
    options: Options,
    output: &mut dyn OutputInterface,
) -> Result<Statements> {
    if plan.migrations.is_empty() {
        log(output, Level::Notice, "No migrations to execute.")?;
        return Ok(Vec::new());
    }
    let start = Instant::now();
    let connection = &migrations.connection;
    let mut migrator = Migrator {
        migrations,
        storage: migrations.storage(),
        options,
        output,
        schema: None,
    };
    let statements = if options.mode == Mode::AllOrNothing {
        if let Some(migration) = plan.migrations.iter().find(|each| !each.transactional) {
            return Err(conflict(migration));
        }
        let begun = connection.begin_transaction().await;
        begun.map_err(|error| dbal(&error))?;
        let result = migrator.execute_all(plan).await;
        ended(match result {
            Ok(_) => connection.commit().await,
            Err(_) => connection.roll_back().await,
        })?;
        result?
    } else {
        migrator.execute_all(plan).await?
    };
    let count: usize = statements
        .iter()
        .map(|(_, statements)| statements.len())
        .sum();
    let message = format!(
        "finished in {}ms, {} migrations executed, {count} sql queries",
        milliseconds(start),
        statements.len()
    );
    log(output, Level::Notice, &message)?;
    Ok(statements)
}

/// `FileQueryWriter::write()`: the statements in one file. In a folder, the
/// file has the name `doctrine_migration_TIME.sql`.
pub fn write(path: &Path, statements: &Statements, output: &mut dyn OutputInterface) -> Result<()> {
    let now = DateTimeImmutable::now();
    let path = if path.is_dir() {
        let name = format!("doctrine_migration_{}.sql", now.format("YmdHis"));
        path.join(name)
    } else {
        path.to_owned()
    };
    let shown = path.display();
    log(
        output,
        Level::Info,
        &format!("Writing migration file to \"{shown}\""),
    )?;
    let time = now.format("Y-m-d H:i:s");
    let mut text = format!("-- Doctrine Migration File Generated on {time}\n");
    for (version, statements) in statements {
        text.extend(["\n-- Version ", version, "\n"]);
        for statement in statements {
            text.extend([statement, ";\n"]);
        }
    }
    fs::write(&path, text).map_err(|error| runtime(format!("Cannot write \"{shown}\": {error}")))
}
