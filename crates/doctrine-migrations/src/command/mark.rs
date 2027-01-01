//! Port of `VersionCommand.php` and `RollupCommand.php`: the commands that
//! change only the table with the versions.

use php2rs_compatibility_tools::value::Value;
use symfony_console::command::command::Command;
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::input::SuggestedValues;
use symfony_console::input::input::Input;
use symfony_console::input::input_argument::OPTIONAL;
use symfony_console::input::input_option::VALUE_REQUIRED;
use symfony_console::output::output::OutputInterface;
use symfony_console::style::symfony_style::SymfonyStyle;

use super::{CANCELLED, Definition, SUCCESS, flag, has, is_wanted, option, text, wait};
use crate::exception::{already_exists, invalid_option, rollup_failed, unknown_version};
use crate::plan::{Direction, State};
use crate::storage::{Duration, Outcome};
use crate::{Migrations, migration};

pub(super) fn definitions() -> Vec<Definition> {
    vec![
        Definition {
            name: "version",
            description: "Manually add and delete migration versions from the version table.",
            help: include_str!("help/version.txt"),
            configure,
            execute: version,
        },
        Definition {
            name: "rollup",
            description: "Rollup migrations by deleting all tracked versions and insert the one \
                          version that exists.",
            help: include_str!("help/rollup.txt"),
            configure: |_| Ok(()),
            execute: rollup,
        },
    ]
}

fn configure(command: &mut Command) -> Result<()> {
    let description = "The version to add or delete.";
    let suggested = SuggestedValues::None;
    command.add_argument(
        "version",
        Some(OPTIONAL),
        description,
        Value::Null,
        suggested,
    )?;
    flag(command, "add", "Add the specified version.")?;
    flag(command, "delete", "Delete the specified version.")?;
    flag(command, "all", "Apply to all the versions.")?;
    let description = "Apply from specified version.";
    option(command, "range-from", VALUE_REQUIRED, description)?;
    let description = "Apply to specified version.";
    option(command, "range-to", VALUE_REQUIRED, description)
}

fn wrong(message: &str) -> ConsoleError {
    ConsoleError::Thrown(invalid_option(message))
}

/// What `migrations:version` does.
struct Marker<'a> {
    migrations: &'a Migrations,
    state: State,
    direction: Direction,
}

impl Marker<'_> {
    fn complete(&self, style: &mut SymfonyStyle<'_>, version: &str) -> Result<()> {
        let outcome = Outcome {
            version,
            direction: self.direction,
            duration: Duration::NotRun,
        };
        wait(self.migrations.storage().complete(&outcome))?;
        let done = match self.direction {
            Direction::Up => "added to",
            Direction::Down => "deleted from",
        };
        style.text(&[&format!(
            "<info>{version}</info> {done} the version table.\n"
        )])
    }

    /// `mark()`: `many` says that the version is one of many, and then it is
    /// not an error when there is nothing to do.
    fn mark(&self, style: &mut SymfonyStyle<'_>, version: &str, many: bool) -> Result<()> {
        let is_executed = self.state.is_executed(version);
        let is_available = self.state.find(version).is_some();
        if self.direction == Direction::Up {
            return match (is_available, is_executed) {
                (false, _) => Err(ConsoleError::Thrown(unknown_version(version))),
                (true, false) => self.complete(style, version),
                (true, true) if many => Ok(()),
                (true, true) => Err(ConsoleError::Thrown(already_exists(version))),
            };
        }
        if !is_executed {
            if !many || !is_available {
                let message = format!("{version} is not in the version table, nothing to delete.");
                style.warning(&[&message])?;
            }
            return Ok(());
        }
        let question = "WARNING! You are about to delete a migration version from the version \
                        table that has no corresponding migration file.Do you want to delete this \
                        migration from the migrations table?";
        // As in PHP, the answer has no effect on what follows.
        if !is_available && !style.confirm(question, true)? {
            return self.complete(style, version);
        }
        self.complete(style, version)
    }

    /// `markVersions()`.
    fn mark_all(&self, style: &mut SymfonyStyle<'_>, input: &Input) -> Result<()> {
        let from = text(&input.get_option("range-from")?);
        let to = text(&input.get_option("range-to")?);
        let all = has(input, "all")?;
        if all && (from.is_some() || to.is_some()) {
            return Err(wrong(
                "Options --all and --range-to/--range-from both used. You should use only one of \
                 them.",
            ));
        }
        if from.is_some() != to.is_some() {
            return Err(wrong(
                "Options --range-to and --range-from should be used together.",
            ));
        }
        let available = self.state.available.iter().map(|each| &each.version);
        if all {
            if self.direction == Direction::Down {
                for executed in &self.state.executed {
                    self.mark(style, &executed.version, false)?;
                }
            }
            for version in available {
                self.mark(style, version, true)?;
            }
        } else if let Some(version) = text(&input.get_argument("version")?) {
            self.mark(style, &version, false)?;
        } else if let (Some(from), Some(to)) = (from, to) {
            let mut is_inside = false;
            for version in available {
                is_inside |= *version == from;
                if is_inside {
                    self.mark(style, version, true)?;
                }
                if *version == to {
                    break;
                }
            }
        } else {
            return Err(wrong(
                "You must specify the version or use the --all argument.",
            ));
        }
        Ok(())
    }
}

/// `VersionCommand`.
fn version(
    migrations: &Migrations,
    input: &mut Input,
    output: &mut dyn OutputInterface,
) -> Result<i64> {
    let direction = match (has(input, "add")?, has(input, "delete")?) {
        (true, _) => Direction::Up,
        (false, true) => Direction::Down,
        (false, false) => {
            return Err(wrong(
                "You must specify whether you want to --add or --delete the specified version.",
            ));
        }
    };
    let mut style = SymfonyStyle::new(input, output)?;
    let question = "WARNING! You are about to add, delete or synchronize migration versions from \
                    the version table that could result in data lost. Are you sure you wish to \
                    continue?";
    if !super::can_execute(&mut style, question)? {
        style.error(&["Migration cancelled!"])?;
        return Ok(SUCCESS);
    }
    let marker = Marker {
        migrations,
        state: wait(State::read(migrations))?,
        direction,
    };
    marker.mark_all(&mut style, input)?;
    Ok(SUCCESS)
}

/// `RollupCommand` and `Rollup.php`.
fn rollup(
    migrations: &Migrations,
    input: &mut Input,
    output: &mut dyn OutputInterface,
) -> Result<i64> {
    let mut style = SymfonyStyle::new(input, output)?;
    if !is_wanted(migrations, &mut style)? {
        style.error(&["Migration cancelled!"])?;
        return Ok(CANCELLED);
    }
    let storage = migrations.storage();
    wait(storage.initialize())?;
    let available = migration::all(&migrations.configuration);
    let available = available.map_err(ConsoleError::Thrown)?;
    let [migration] = available.as_slice() else {
        return Err(ConsoleError::Thrown(rollup_failed(
            if available.is_empty() {
                "No migrations found."
            } else {
                "Too many migrations."
            },
        )));
    };
    let version = &migration.version;
    wait(storage.reset())?;
    let outcome = Outcome {
        version,
        direction: Direction::Up,
        duration: Duration::NotRun,
    };
    wait(storage.complete(&outcome))?;
    style.success(&[&format!("Rolled up migrations to version {version}")])?;
    Ok(SUCCESS)
}
