//! Port of `src/Tools/Console/Command`: the commands with the names that the
//! bundle gives them, such as `doctrine:migrations:migrate`.

mod create;
mod mark;
mod migrate;
mod show;

use std::path::{Path, PathBuf};
use std::{env, fmt};

use php2rs_compatibility_tools::value::Value;
use symfony_console::attribute::as_command::AsCommand;
use symfony_console::command::command::{Command, CommandHandler};
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::input::SuggestedValues;
use symfony_console::input::input::Input;
use symfony_console::input::input_option::{Shortcut, VALUE_NONE};
use symfony_console::output::output::OutputInterface;
use symfony_console::style::symfony_style::SymfonyStyle;

use crate::Migrations;
use crate::blocking::block_on;
use crate::storage::{Storage, database_name};

const SUCCESS: i64 = 0;
const FAILURE: i64 = 1;
/// The exit code when the user says no.
const CANCELLED: i64 = 3;

/// `execute()` of a command.
type Execute = fn(&Migrations, &mut Input, &mut dyn OutputInterface) -> Result<i64>;

/// A command: the attribute `#[AsCommand]` and the methods.
#[derive(Clone, Copy)]
struct Definition {
    /// The name after `doctrine:migrations:`.
    name: &'static str,
    description: &'static str,
    help: &'static str,
    configure: fn(&mut Command) -> Result<()>,
    execute: Execute,
}

struct Handler {
    definition: Definition,
    migrations: Migrations,
}

impl fmt::Debug for Handler {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Handler")
            .field("name", &self.definition.name)
            .finish_non_exhaustive()
    }
}

impl CommandHandler for Handler {
    fn class(&self) -> &'static str {
        "Doctrine\\Migrations\\Tools\\Console\\Command\\DoctrineCommand"
    }

    fn attribute(&self) -> Option<AsCommand> {
        let name = format!("doctrine:migrations:{}", self.definition.name);
        let description = Some(self.definition.description);
        Some(AsCommand::with(&name, description, &[], false, None, &[]))
    }

    fn configure(&mut self, command: &mut Command) -> Result<()> {
        command.set_help(self.definition.help);
        (self.definition.configure)(command)
    }

    fn execute(
        &mut self,
        _command: &mut Command,
        input: &mut Input,
        output: &mut dyn OutputInterface,
    ) -> Result<i64> {
        (self.definition.execute)(&self.migrations, input, output)
    }
}

fn definitions() -> impl Iterator<Item = Definition> {
    let definitions = [
        create::definitions(),
        mark::definitions(),
        migrate::definitions(),
        show::definitions(),
    ];
    definitions.into_iter().flatten()
}

fn command(definition: Definition, migrations: &Migrations) -> Result<Command> {
    let migrations = migrations.clone();
    let handler = Handler {
        definition,
        migrations,
    };
    Command::with_handler(handler, None)
}

/// All commands of the package.
pub fn all(migrations: &Migrations) -> Result<Vec<Command>> {
    definitions()
        .map(|definition| command(definition, migrations))
        .collect()
}

/// The command of a class of the package, such as `MigrateCommand`; `None`
/// when there is no such class.
pub fn of_class(class: &str, migrations: &Migrations) -> Option<Result<Command>> {
    let name = CLASSES.iter().find(|(known, _)| *known == class)?.1;
    definitions()
        .find(|definition| definition.name == name)
        .map(|definition| command(definition, migrations))
}

/// The classes of the commands, with the names after `doctrine:migrations:`.
pub const CLASSES: [(&str, &str); 13] = [
    ("CurrentCommand", "current"),
    ("DiffCommand", "diff"),
    ("DumpSchemaCommand", "dump-schema"),
    ("ExecuteCommand", "execute"),
    ("GenerateCommand", "generate"),
    ("LatestCommand", "latest"),
    ("ListCommand", "list"),
    ("MigrateCommand", "migrate"),
    ("RollupCommand", "rollup"),
    ("StatusCommand", "status"),
    ("SyncMetadataCommand", "sync-metadata-storage"),
    ("UpToDateCommand", "up-to-date"),
    ("VersionCommand", "version"),
];

/// Runs a call of the package, which gives the errors of PHP.
fn wait<T>(future: impl Future<Output = crate::Result<T>>) -> Result<T> {
    block_on(future).map_err(ConsoleError::Thrown)
}

/// Adds an option: a flag, or with one of the modes for a value.
fn option(command: &mut Command, name: &str, mode: i64, description: &str) -> Result<()> {
    let default = Value::Null;
    let shortcut = Shortcut::None;
    let suggested = SuggestedValues::None;
    command.add_option(name, shortcut, Some(mode), description, default, suggested)?;
    Ok(())
}

fn flag(command: &mut Command, name: &str, description: &str) -> Result<()> {
    option(command, name, VALUE_NONE, description)
}

fn has(input: &Input, name: &str) -> Result<bool> {
    Ok(input.get_option(name)?.is_truthy())
}

fn text(value: &Value) -> Option<String> {
    let text = value.to_php_string()?.to_string_lossy().into_owned();
    (!text.is_empty()).then_some(text)
}

/// `canExecute()`: asks when the input can answer.
fn can_execute(style: &mut SymfonyStyle<'_>, question: &str) -> Result<bool> {
    if !style.input().is_interactive() {
        return Ok(true);
    }
    style.confirm(question, true)
}

/// The question before a command that changes the tables.
fn is_wanted(migrations: &Migrations, style: &mut SymfonyStyle<'_>) -> Result<bool> {
    let name = wait(database_name(&migrations.connection))?;
    let name = name.unwrap_or_else(|| "<unnamed>".to_owned());
    can_execute(
        style,
        &format!(
            "WARNING! You are about to execute a migration in database \"{name}\" that could \
             result in schema changes and data loss. Are you sure you wish to continue?"
        ),
    )
}

/// The value of `--write-sql`: the folder of the process when it has no path.
fn sql_path(input: &Input) -> Result<Option<PathBuf>> {
    Ok(match input.get_option("write-sql")? {
        Value::Bool(false) => None,
        value => match text(&value) {
            Some(path) => Some(PathBuf::from(path)),
            None => env::current_dir().ok(),
        },
    })
}

/// `isPathWritable()`, without a look at the permissions: the write gives an
/// error for these.
fn is_possible(path: &Path) -> bool {
    path.exists()
        || path
            .parent()
            .is_some_and(|folder| folder.as_os_str().is_empty() || folder.is_dir())
}

impl Migrations {
    pub(crate) fn storage(&self) -> Storage<'_> {
        Storage {
            connection: &self.connection,
            table: &self.configuration.table,
        }
    }
}
