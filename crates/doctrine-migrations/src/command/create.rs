//! Port of `DiffCommand.php`, `GenerateCommand.php` and
//! `DumpSchemaCommand.php`: the commands that make a new file.

use php2rs_compatibility_tools::value::{PhpArray, Value};
use symfony_console::command::command::Command;
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::input::input::Input;
use symfony_console::input::input_option::{VALUE_IS_ARRAY, VALUE_REQUIRED};
use symfony_console::output::output::OutputInterface;
use symfony_console::style::symfony_style::SymfonyStyle;

use super::{CANCELLED, Definition, SUCCESS, can_execute, flag, has, option, text, wait};
use crate::Migrations;
use crate::exception::{is_no_changes, no_dump, no_path};
use crate::generator::{Change, Tables, difference, dump as dump_tables, version, write};
use crate::plan::State;

pub(super) fn definitions() -> Vec<Definition> {
    vec![
        Definition {
            name: "diff",
            description: "Generate a migration by comparing your current database to your \
                          mapping information.",
            help: include_str!("help/diff.txt"),
            configure: configure_diff,
            execute: diff,
        },
        Definition {
            name: "generate",
            description: "Generate a blank migration class.",
            help: include_str!("help/generate.txt"),
            configure: |command| option(command, "namespace", VALUE_REQUIRED, NAMESPACE),
            execute: generate,
        },
        Definition {
            name: "dump-schema",
            description: "Dump the schema for your database to a migration.",
            help: include_str!("help/dump_schema.txt"),
            configure: |command| {
                let description = "Namespace to use for the generated migrations (defaults to \
                                   the first namespace definition).";
                option(command, "namespace", VALUE_REQUIRED, description)?;
                let mode = VALUE_REQUIRED | VALUE_IS_ARRAY;
                let description = "Filter the tables to dump via Regex.";
                option(command, "filter-tables", mode, description)
            },
            execute: dump,
        },
    ]
}

const NAMESPACE: &str =
    "The namespace to use for the migration (must be in the list of configured namespaces)";

/// `getNamespace()`: asks when there are several.
fn namespace(migrations: &Migrations, style: &mut SymfonyStyle<'_>) -> Result<String> {
    let folders = &migrations.configuration.folders;
    let given = text(&style.input().get_option("namespace")?);
    let namespace = match (given, folders.as_slice()) {
        (Some(given), _) => given,
        (None, []) => String::new(),
        (None, [(only, _)]) => only.clone(),
        (None, [(first, _), ..]) => {
            let mut names = PhpArray::new();
            for (namespace, _) in folders {
                let _ = names.push(Value::from(namespace.as_str()));
            }
            let question = "Please choose a namespace (defaults to the first one)";
            let answer = style.choice(question, names, Value::from(0_i64), false)?;
            let chosen = text(&answer).unwrap_or_else(|| first.clone());
            let message = format!("You have selected the \"{chosen}\" namespace");
            style.text(&[&message])?;
            chosen
        }
    };
    if folders.iter().any(|(known, _)| *known == namespace) {
        Ok(namespace)
    } else {
        Err(ConsoleError::Thrown(no_path(&namespace)))
    }
}

fn configure_diff(command: &mut Command) -> Result<()> {
    option(command, "namespace", VALUE_REQUIRED, NAMESPACE)?;
    let description = "Tables which are filtered by Regular Expression.";
    option(command, "filter-expression", VALUE_REQUIRED, description)?;
    let description = "Do not throw an exception when no changes are detected.";
    flag(command, "allow-empty-diff", description)?;
    let description = "Generate a full migration as if the current database was empty.";
    flag(command, "from-empty-schema", description)
}

/// Writes the file, and shows how to run it. The commands use different
/// characters around the version.
fn finish(
    migrations: &Migrations,
    namespace: &str,
    style: &mut SymfonyStyle<'_>,
    change: &Change,
    [start, quote, end]: [&str; 3],
) -> Result<()> {
    let version = version(namespace);
    let path = write(migrations, &version, change).map_err(ConsoleError::Thrown)?;
    let version = if quote == "\"" {
        version.replace('\\', "\\\\")
    } else {
        version
    };
    let mut lines = vec![
        format!("{start} \"<info>{}</info>\"", path.display()),
        String::new(),
        format!(
            "To run just this migration for testing purposes, you can use \
             <info>migrations:execute --up {quote}{version}{quote}</info>"
        ),
        String::new(),
        format!(
            "To revert the migration you can use \
             <info>migrations:execute --down {quote}{version}{quote}</info>"
        ),
        String::new(),
    ];
    if !end.is_empty() {
        lines.extend([end.to_owned(), String::new()]);
    }
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
    style.text(&lines)
}

/// `checkNewMigrationsOrExecutedUnavailable()`: whether to continue.
fn accepts(style: &mut SymfonyStyle<'_>, state: &State) -> Result<bool> {
    let (new, unavailable) = (state.new_migrations().len(), state.unavailable().len());
    if new == 0 && unavailable == 0 {
        return Ok(true);
    }
    if new != 0 {
        style.warning(&[&format!("You have {new} available migrations to execute.")])?;
    }
    if unavailable != 0 {
        style.warning(&[&format!(
            "You have {unavailable} previously executed migrations in the database that are not \
             registered migrations."
        )])?;
    }
    can_execute(style, "Are you sure you wish to continue?")
}

/// `DiffCommand`.
fn diff(
    migrations: &Migrations,
    input: &mut Input,
    output: &mut dyn OutputInterface,
) -> Result<i64> {
    let mut style = SymfonyStyle::new(input, output)?;
    let tables = Tables {
        only: text(&input.get_option("filter-expression")?),
        from_empty: has(input, "from-empty-schema")?,
    };
    let namespace = namespace(migrations, &mut style)?;
    let state = wait(State::read(migrations))?;
    if !accepts(&mut style, &state)? {
        style.error(&["Migration cancelled!"])?;
        return Ok(CANCELLED);
    }
    let change = match wait(difference(migrations, &tables)) {
        Err(ConsoleError::Thrown(error))
            if is_no_changes(&error) && has(input, "allow-empty-diff")? =>
        {
            style.error(&[&error.message.to_string_lossy()])?;
            return Ok(SUCCESS);
        }
        change => change?,
    };
    let start = "Generated new migration class to";
    finish(
        migrations,
        &namespace,
        &mut style,
        &change,
        [start, "\"", ""],
    )?;
    Ok(SUCCESS)
}

/// `GenerateCommand`.
fn generate(
    migrations: &Migrations,
    input: &mut Input,
    output: &mut dyn OutputInterface,
) -> Result<i64> {
    let mut style = SymfonyStyle::new(input, output)?;
    let namespace = namespace(migrations, &mut style)?;
    let start = "Generated new migration class to";
    let change = Change::default();
    finish(
        migrations,
        &namespace,
        &mut style,
        &change,
        [start, "'", ""],
    )?;
    Ok(SUCCESS)
}

/// `DumpSchemaCommand`.
fn dump(
    migrations: &Migrations,
    input: &mut Input,
    output: &mut dyn OutputInterface,
) -> Result<i64> {
    let mut style = SymfonyStyle::new(input, output)?;
    let namespace = namespace(migrations, &mut style)?;
    let without = style.input().get_option("filter-tables")?;
    let without: Vec<String> = without
        .as_array()
        .map_or_default(|without| without.values().filter_map(text).collect());
    if !wait(State::read(migrations))?.available.is_empty() {
        return Err(ConsoleError::Thrown(no_dump(&namespace)));
    }
    let change = wait(dump_tables(migrations, &without))?;
    let start = "Dumped your schema to a new migration class at";
    let end = "To use this as a rollup migration you can use the <info>migrations:rollup</info> \
               command.";
    finish(
        migrations,
        &namespace,
        &mut style,
        &change,
        [start, "\"", end],
    )?;
    Ok(SUCCESS)
}
