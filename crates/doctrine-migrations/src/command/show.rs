//! Port of `StatusCommand.php`, `ListCommand.php`, `UpToDateCommand.php`,
//! `CurrentCommand.php`, `LatestCommand.php` and
//! `Tools/Console/Helper/MigrationStatusInfosHelper.php`.

use php2rs_compatibility_tools::value::Value;
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::helper::table::{Row, Table};
use symfony_console::helper::table_cell::{Cell, CellOption, TableCell};
use symfony_console::input::SuggestedValues;
use symfony_console::input::input::Input;
use symfony_console::input::input_option::{Shortcut, VALUE_NONE};
use symfony_console::output::output::OutputInterface;
use symfony_console::style::symfony_style::SymfonyStyle;

use super::{Definition, SUCCESS, has, wait};
use crate::Migrations;
use crate::plan::{START, State};
use crate::storage::database_name;

pub(super) fn definitions() -> Vec<Definition> {
    vec![
        Definition {
            name: "status",
            description: "View the status of a set of migrations.",
            help: include_str!("help/status.txt"),
            configure: |_| Ok(()),
            execute: status,
        },
        Definition {
            name: "list",
            description: "Display a list of all available migrations and their status.",
            help: include_str!("help/list.txt"),
            configure: |_| Ok(()),
            execute: list,
        },
        Definition {
            name: "up-to-date",
            description: "Tells you if your schema is up-to-date.",
            help: include_str!("help/up_to_date.txt"),
            configure: |command| {
                let options = [
                    (
                        "fail-on-unregistered",
                        "u",
                        "Whether to fail when there are unregistered extra migrations found",
                    ),
                    (
                        "list-migrations",
                        "l",
                        "Show a list of missing or not migrated versions.",
                    ),
                ];
                for (name, shortcut, description) in options {
                    let (mode, suggested) = (Some(VALUE_NONE), SuggestedValues::None);
                    let shortcut = Shortcut::One(shortcut);
                    command.add_option(
                        name,
                        shortcut,
                        mode,
                        description,
                        Value::Null,
                        suggested,
                    )?;
                }
                Ok(())
            },
            execute: up_to_date,
        },
        Definition {
            name: "current",
            description: "Outputs the current version",
            help: "",
            configure: |_| Ok(()),
            execute: current,
        },
        Definition {
            name: "latest",
            description: "Outputs the latest version",
            help: "",
            configure: |_| Ok(()),
            execute: latest,
        },
    ]
}

/// `getFormattedVersionAlias()`.
fn formatted(state: &State, alias: &str) -> String {
    let version = state.resolve(alias).ok().flatten();
    match (version.as_deref(), alias) {
        (None, "next") => "Already at latest version".to_owned(),
        (Some(START), _) => "<comment>0</comment>".to_owned(),
        (version, _) => format!("<comment>{} </comment>", version.unwrap_or_default()),
    }
}

/// A number, with a mark when it is not zero.
fn marked(count: usize, mark: &str) -> String {
    match count {
        0 => "0".to_owned(),
        count => format!("<{mark}>{count}</{mark}>"),
    }
}

/// `showMigrationsInfo()`.
fn status(
    migrations: &Migrations,
    _input: &mut Input,
    output: &mut dyn OutputInterface,
) -> Result<i64> {
    let state = wait(State::read(migrations))?;
    let configuration = &migrations.configuration;
    let name = wait(database_name(&migrations.connection))?;
    let groups: [(&str, Vec<(&str, String)>); 5] = [
        (
            "Storage",
            vec![
                (
                    "Type",
                    "Doctrine\\Migrations\\Metadata\\Storage\\TableMetadataStorageConfiguration"
                        .to_owned(),
                ),
                ("Table Name", configuration.table.name.clone()),
                ("Column Name", configuration.table.version.clone()),
            ],
        ),
        ("Database", vec![("Name", name.unwrap_or_default())]),
        (
            "Versions",
            vec![
                ("Previous", formatted(&state, "prev")),
                ("Current", formatted(&state, "current")),
                ("Next", formatted(&state, "next")),
                ("Latest", formatted(&state, "latest")),
            ],
        ),
        (
            "Migrations",
            vec![
                ("Executed", state.executed.len().to_string()),
                (
                    "Executed Unavailable",
                    marked(state.unavailable().len(), "error"),
                ),
                ("Available", state.available.len().to_string()),
                ("New", marked(state.new_migrations().len(), "question")),
            ],
        ),
        (
            "Migration Namespaces",
            configuration
                .folders
                .iter()
                .map(|(namespace, folder)| (namespace.as_str(), folder.clone()))
                .collect(),
        ),
    ];
    let mut table = Table::new(output);
    let across = [("colspan", CellOption::Int(3))];
    let title = TableCell::with_options("Configuration", &across)?;
    table.set_header_rows(vec![Row::cells([title])]);
    for (index, (group, lines)) in groups.into_iter().enumerate() {
        if index > 0 {
            table.add_row(Row::cells([TableCell::separator(&across)?]));
        }
        let height = i64::try_from(lines.len()).unwrap_or(1);
        let mut title = Some(TableCell::with_options(
            format!("<info>{group}</info>"),
            &[("rowspan", CellOption::Int(height))],
        )?);
        for (name, value) in lines {
            let title = title.take().map(Cell::from);
            let cells = title
                .into_iter()
                .chain([Cell::from(name), Cell::from(value)]);
            table.add_row(Row::cells(cells));
        }
    }
    table.render()?;
    Ok(SUCCESS)
}

/// `listVersions()`.
fn show_versions(state: &State, versions: &[&str], output: &mut dyn OutputInterface) -> Result<()> {
    let mut table = Table::new(output);
    let across = [("colspan", CellOption::Int(4))];
    let title = TableCell::with_options("Migration Versions", &across)?;
    let names = [
        "Migration",
        "Status",
        "Migrated At",
        "Execution Time",
        "Description",
    ];
    table.set_header_rows(vec![Row::cells([title]), Row::cells(names)]);
    for version in versions {
        let executed = state.executed.iter().find(|each| each.version == *version);
        let available = state.find(version);
        let status = match (executed, available) {
            (Some(_), Some(_)) => "<info>migrated</info>",
            (Some(_), None) => "<error>migrated, not available</error>",
            (None, _) => "<comment>not migrated</comment>",
        };
        let time = executed.and_then(|each| each.time);
        table.add_row(Row::cells([
            (*version).to_owned(),
            status.to_owned(),
            executed
                .and_then(|each| each.at.clone())
                .unwrap_or_default(),
            time.map_or_else(String::new, |time| format!("{}s", seconds(time))),
            available.map_or_else(String::new, |each| each.description.clone()),
        ]));
    }
    table.render()
}

/// Milliseconds as PHP shows the number of seconds.
fn seconds(milliseconds: i64) -> String {
    let (seconds, rest) = (milliseconds / 1000, milliseconds % 1000);
    let text = format!("{seconds}.{rest:03}");
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// `ListCommand`.
fn list(
    migrations: &Migrations,
    _input: &mut Input,
    output: &mut dyn OutputInterface,
) -> Result<i64> {
    let state = wait(State::read(migrations))?;
    let executed = state.executed.iter().map(|each| each.version.as_str());
    let available = state.available.iter().map(|each| each.version.as_str());
    let mut versions: Vec<&str> = available.chain(executed).collect();
    versions.sort_by(|a, b| migrations.configuration.comparator.compare(a, b));
    versions.dedup();
    show_versions(&state, &versions, output)?;
    Ok(SUCCESS)
}

/// `UpToDateCommand`.
fn up_to_date(
    migrations: &Migrations,
    input: &mut Input,
    output: &mut dyn OutputInterface,
) -> Result<i64> {
    let state = wait(State::read(migrations))?;
    let (new, unavailable) = (state.new_migrations(), state.unavailable());
    let mut style = SymfonyStyle::new(input, output)?;
    if new.is_empty() && unavailable.is_empty() {
        style.success(&["Up-to-date! No migrations to execute."])?;
        return Ok(SUCCESS);
    }
    let mut exit_code = if new.is_empty() {
        SUCCESS
    } else {
        let end = if new.len() > 1 { "s are" } else { " is" };
        style.error(&[&format!(
            "Out-of-date! {} migration{end} available to execute.",
            new.len()
        )])?;
        1
    };
    if !unavailable.is_empty() {
        let (verb, end) = if unavailable.len() > 1 {
            ("are not", "s")
        } else {
            ("is not a", "")
        };
        style.error(&[&format!(
            "You have {} previously executed migration{end} in the database that {verb} \
             registered migration{end}.",
            unavailable.len()
        )])?;
        if has(input, "fail-on-unregistered")? {
            exit_code = 2;
        }
    }
    if has(input, "list-migrations")? {
        let new = new.iter().map(|each| each.version.as_str());
        let unavailable = unavailable.iter().map(|each| each.version.as_str());
        let mut versions: Vec<&str> = new.chain(unavailable).collect();
        versions.sort_by(|a, b| migrations.configuration.comparator.compare(a, b));
        show_versions(&state, &versions, style.output())?;
        style.new_line(1)?;
    }
    Ok(exit_code)
}

/// The version and its description, as the two next commands show it.
fn show_version(
    input: &Input,
    output: &mut dyn OutputInterface,
    version: &str,
    description: &str,
) -> Result<i64> {
    let description = match description {
        "" => String::new(),
        description => format!(" - {description}"),
    };
    let line = format!("<info>{version}</info>{description}\n");
    SymfonyStyle::new(input, output)?.text(&[&line])?;
    Ok(SUCCESS)
}

/// `CurrentCommand`.
fn current(
    migrations: &Migrations,
    input: &mut Input,
    output: &mut dyn OutputInterface,
) -> Result<i64> {
    let state = wait(State::read(migrations))?;
    let version = state.resolve("current").map_err(ConsoleError::Thrown)?;
    let version = version.unwrap_or_default();
    let description = match state.find(&version) {
        _ if version == START => "(No migration executed yet)",
        Some(migration) => &migration.description,
        None => "(Migration info not available)",
    };
    show_version(input, output, &version, description)
}

/// `LatestCommand`.
fn latest(
    migrations: &Migrations,
    input: &mut Input,
    output: &mut dyn OutputInterface,
) -> Result<i64> {
    let state = wait(State::read(migrations))?;
    let version = state.resolve("latest").map_err(ConsoleError::Thrown)?;
    let version = version.unwrap_or_default();
    let Some(migration) = state.find(&version) else {
        return Err(ConsoleError::Thrown(crate::exception::class_not_found(
            &version,
        )));
    };
    show_version(input, output, &version, &migration.description)
}
