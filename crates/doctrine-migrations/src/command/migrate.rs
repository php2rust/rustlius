//! Port of `MigrateCommand.php`, `ExecuteCommand.php` and
//! `SyncMetadataCommand.php`.

use php2rs_compatibility_tools::value::Value;
use symfony_console::command::command::Command;
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::formatter::output_formatter::OutputFormatter;
use symfony_console::input::SuggestedValues;
use symfony_console::input::input::Input;
use symfony_console::input::input_argument::{IS_ARRAY, OPTIONAL, REQUIRED};
use symfony_console::input::input_option::{Shortcut, VALUE_OPTIONAL};
use symfony_console::output::output::OutputInterface;
use symfony_console::style::symfony_style::SymfonyStyle;

use super::{
    CANCELLED, Definition, FAILURE, SUCCESS, can_execute, flag, has, is_possible, is_wanted,
    sql_path, text, wait,
};
use crate::Migrations;
use crate::exception::runtime;
use crate::migrator::{Level, Mode, Options, log, migrate as run, write};
use crate::plan::{Direction, Plan, State};

/// The value of `--all-or-nothing` when the input does not have the option.
const ABSENT: &str = "notprovided";

pub(super) fn definitions() -> Vec<Definition> {
    vec![
        Definition {
            name: "migrate",
            description: "Execute a migration to a specified version or the latest available \
                          version.",
            help: include_str!("help/migrate.txt"),
            configure: configure_migrate,
            execute: migrate,
        },
        Definition {
            name: "execute",
            description: "Execute one or more migration versions up or down manually.",
            help: include_str!("help/execute.txt"),
            configure: configure_execute,
            execute,
        },
        Definition {
            name: "sync-metadata-storage",
            description: "Ensures that the metadata storage is at the latest version.",
            help: include_str!("help/sync_metadata.txt"),
            configure: |_| Ok(()),
            execute: synchronize,
        },
    ]
}

/// The options that both commands have.
fn configure(command: &mut Command) -> Result<()> {
    let description = "The path to output the migration SQL file. Defaults to current working \
                       directory.";
    let (shortcut, suggested) = (Shortcut::None, SuggestedValues::None);
    let mode = Some(VALUE_OPTIONAL);
    command.add_option(
        "write-sql",
        shortcut,
        mode,
        description,
        false.into(),
        suggested,
    )?;
    flag(command, "dry-run", "Execute the migration as a dry run.")
}

fn configure_migrate(command: &mut Command) -> Result<()> {
    let description = "The version FQCN or alias (first, prev, next, latest) to migrate to.";
    let suggested = SuggestedValues::None;
    command.add_argument(
        "version",
        Some(OPTIONAL),
        description,
        "latest".into(),
        suggested,
    )?;
    configure(command)?;
    flag(command, "query-time", "Time all the queries individually.")?;
    let description = "Do not throw an exception if no migration is available.";
    flag(command, "allow-no-migration", description)?;
    let description = "Wrap the entire migration in a transaction.";
    let (shortcut, suggested) = (Shortcut::None, SuggestedValues::None);
    let (mode, default) = (Some(VALUE_OPTIONAL), ABSENT.into());
    command.add_option(
        "all-or-nothing",
        shortcut,
        mode,
        description,
        default,
        suggested,
    )?;
    let description = "Disable wrapping the entire migration in a transaction.";
    flag(command, "no-all-or-nothing", description)
}

fn configure_execute(command: &mut Command) -> Result<()> {
    let mode = Some(REQUIRED | IS_ARRAY);
    let suggested = SuggestedValues::None;
    let description = "The versions to execute.";
    command.add_argument("versions", mode, description, Value::Null, suggested)?;
    configure(command)?;
    flag(command, "up", "Execute the migration up.")?;
    flag(command, "down", "Execute the migration down.")?;
    flag(command, "query-time", "Time all the queries individually.")
}

/// `getMigratorConfiguration()`.
fn options(migrations: &Migrations, input: &Input) -> Result<Options> {
    let mut all_or_nothing = migrations.configuration.all_or_nothing;
    if input.has_option("all-or-nothing") {
        let wanted = input.get_option("all-or-nothing")?;
        let is_present = text(&wanted).as_deref() != Some(ABSENT);
        let is_refused = has(input, "no-all-or-nothing")?;
        if is_present && is_refused {
            let message = "Providing --all-or-nothing and --no-all-or-nothing simultaneously is \
                           forbidden.";
            return Err(ConsoleError::Thrown(runtime(message)));
        }
        if is_present || is_refused {
            all_or_nothing = !is_refused && (wanted.is_null() || wanted.is_truthy());
        }
    }
    let mode = if has(input, "dry-run")? {
        Mode::DryRun
    } else if all_or_nothing {
        Mode::AllOrNothing
    } else {
        Mode::Each
    };
    Ok(Options {
        mode,
        time_queries: has(input, "query-time")?,
    })
}

/// `exitForAlias()`.
fn nothing_to_do(style: &mut SymfonyStyle<'_>, alias: &str, state: &State) -> Result<i64> {
    let current = state.resolve("current").map_err(ConsoleError::Thrown)?;
    let current = current.unwrap_or_default();
    if ["current", "latest", "first"].contains(&alias) {
        style.success(&[&format!("Already at the {alias} version (\"{current}\")")])?;
    } else if ["next", "prev"].contains(&alias) || alias.starts_with("current") {
        style.error(&[&format!(
            "The version \"{alias}\" couldn't be reached, you are at version \"{current}\""
        )])?;
    } else {
        style.success(&[&format!("You are already at version \"{current}\"")])?;
    }
    Ok(SUCCESS)
}

/// `checkExecutedUnavailableMigrations()`: whether to continue.
fn accepts_unavailable(style: &mut SymfonyStyle<'_>, state: &State) -> Result<bool> {
    let unavailable = state.unavailable();
    if unavailable.is_empty() {
        return Ok(true);
    }
    style.warning(&[&format!(
        "You have {} previously executed migrations in the database that are not registered \
         migrations.",
        unavailable.len()
    )])?;
    for migration in unavailable {
        style.text(&[&format!(
            "<comment>>></comment> {} (<comment>{}</comment>)",
            migration.at.as_deref().unwrap_or_default(),
            migration.version
        )])?;
    }
    let wanted = can_execute(style, "Are you sure you wish to continue?")?;
    if !wanted {
        style.error(&["Migration cancelled!"])?;
    }
    Ok(wanted)
}

/// Runs a plan, and writes the file of `--write-sql`.
fn run_plan(
    migrations: &Migrations,
    plan: &Plan<'_>,
    input: &Input,
    output: &mut dyn OutputInterface,
) -> Result<()> {
    let options = options(migrations, input)?;
    let statements = wait(run(migrations, plan, options, output))?;
    if let Some(path) = sql_path(input)? {
        write(&path, &statements, output).map_err(ConsoleError::Thrown)?;
    }
    Ok(())
}

/// `MigrateCommand`.
fn migrate(
    migrations: &Migrations,
    input: &mut Input,
    output: &mut dyn OutputInterface,
) -> Result<i64> {
    let mut style = SymfonyStyle::new(input, output)?;
    let dry_run = options(migrations, input)?.mode == Mode::DryRun;
    if !dry_run && !is_wanted(migrations, &mut style)? {
        style.error(&["Migration cancelled!"])?;
        return Ok(CANCELLED);
    }
    wait(migrations.storage().initialize())?;
    let alias = text(&input.get_argument("version")?).unwrap_or_default();
    if let Some(path) = sql_path(input)?.filter(|path| !is_possible(path)) {
        style.error(&[&format!("The path \"{}\" not writeable!", path.display())])?;
        return Ok(FAILURE);
    }
    let state = wait(State::read(migrations))?;
    if state.available.is_empty() {
        let message = format!(
            "The version \"{alias}\" couldn't be reached, there are no registered migrations."
        );
        if has(input, "allow-no-migration")? {
            style.warning(&[&message])?;
            return Ok(SUCCESS);
        }
        style.error(&[&message])?;
        return Ok(FAILURE);
    }
    let Ok(version) = state.resolve(&alias) else {
        let alias = OutputFormatter::escape(&alias);
        style.error(&[&format!("Unknown version: {alias}")])?;
        return Ok(FAILURE);
    };
    let Some(version) = version else {
        return nothing_to_do(&mut style, &alias, &state);
    };
    if !accepts_unavailable(&mut style, &state)? {
        return Ok(CANCELLED);
    }
    let plan = state.plan_until(&version).map_err(ConsoleError::Thrown)?;
    if plan.migrations.is_empty() {
        return nothing_to_do(&mut style, &alias, &state);
    }
    let (note, direction) = (
        if dry_run { " (dry-run)" } else { "" },
        plan.direction.name(),
    );
    let message = format!("Migrating{note} {direction} to {version}");
    log(style.output(), Level::Notice, &message).map_err(ConsoleError::Thrown)?;
    run_plan(migrations, &plan, input, style.output())?;
    style.success(&[&format!("Successfully migrated to version: {version}")])?;
    style.new_line(1)?;
    Ok(SUCCESS)
}

/// `ExecuteCommand`.
fn execute(
    migrations: &Migrations,
    input: &mut Input,
    output: &mut dyn OutputInterface,
) -> Result<i64> {
    let mut style = SymfonyStyle::new(input, output)?;
    let dry_run = options(migrations, input)?.mode == Mode::DryRun;
    if !dry_run && !is_wanted(migrations, &mut style)? {
        style.error(&["Migration cancelled!"])?;
        return Ok(FAILURE);
    }
    wait(migrations.storage().initialize())?;
    let versions = input.get_argument("versions")?;
    let versions: Vec<String> = versions
        .as_array()
        .map_or_default(|versions| versions.values().filter_map(text).collect());
    let direction = if has(input, "down")? {
        Direction::Down
    } else {
        Direction::Up
    };
    if let Some(path) = sql_path(input)?.filter(|path| !is_possible(path)) {
        style.error(&[&format!("The path \"{}\" not writeable!", path.display())])?;
        return Ok(FAILURE);
    }
    let state = wait(State::read(migrations))?;
    let plan = state.plan_for(&versions, direction);
    let plan = plan.map_err(ConsoleError::Thrown)?;
    let (note, name) = (if dry_run { " (dry-run)" } else { "" }, direction.name());
    let versions = versions.join(", ");
    let message = format!("Executing{note} {versions} {name}");
    log(style.output(), Level::Notice, &message).map_err(ConsoleError::Thrown)?;
    run_plan(migrations, &plan, input, style.output())?;
    style.success(&[&format!(
        "Successfully migrated version(s): {versions}: [{}]",
        name.to_uppercase()
    )])?;
    style.new_line(1)?;
    Ok(SUCCESS)
}

/// `SyncMetadataCommand`.
fn synchronize(
    migrations: &Migrations,
    input: &mut Input,
    output: &mut dyn OutputInterface,
) -> Result<i64> {
    wait(migrations.storage().initialize())?;
    SymfonyStyle::new(input, output)?.success(&["Metadata storage synchronized"])?;
    Ok(SUCCESS)
}
