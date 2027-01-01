//! Port of `Generator/Generator.php`, `Generator/DiffGenerator.php`,
//! `Generator/SqlGenerator.php`, `Generator/ClassNameGenerator.php` and
//! `SchemaDumper.php`: makes the files of new migrations.

#![expect(
    clippy::future_not_send,
    reason = "the schema manager and the platforms of DBAL are not `Send`"
)]

use std::fs;
use std::path::{Path, PathBuf};

use php2rs_compatibility_tools::date::{DateTimeImmutable, gmdate};
use php2rs_compatibility_tools::regex::Pcre;
use php2rs_doctrine_dbal::Exception;
use php2rs_doctrine_dbal::schema::{AbstractSchemaManager, ComparatorConfig, Schema};

use crate::exception::{dbal, inside_program, no_changes, no_path, no_tables, runtime};
use crate::migration::is_embedded;
use crate::{Migrations, Result};

/// The file of a new migration.
const TEMPLATE: &str = include_str!("templates/migration.sql");

/// The statements of a new migration.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Change {
    pub up: Vec<String>,
    pub down: Vec<String>,
}

/// Which tables a new migration has.
#[derive(Clone, Debug, Default)]
pub struct Tables {
    /// `--filter-expression`: only the tables that match.
    pub only: Option<String>,
    /// `--from-empty-schema`: as if the database had no tables.
    pub from_empty: bool,
}

/// `generateClassName()`: a new version with the time in UTC.
pub fn version(namespace: &str) -> String {
    let now = gmdate("YmdHis", DateTimeImmutable::now().get_timestamp());
    format!("{namespace}\\Version{now}")
}

/// `generateMigration()`: writes the file of a version, and gives its path.
pub fn write(migrations: &Migrations, version: &str, change: &Change) -> Result<PathBuf> {
    let (namespace, name) = version.rsplit_once('\\').unwrap_or(("", version));
    let mut folders = migrations.configuration.folders.iter();
    let folder = folders.find(|(known, _)| known == namespace);
    let (_, folder) = folder.ok_or_else(|| no_path(namespace))?;
    if is_embedded(folder) {
        return Err(inside_program(namespace));
    }
    let folder = Path::new(folder);
    let path = folder.join(format!("{name}.sql"));
    let lines = |statements: &[String]| {
        let lines = statements.iter().map(|statement| format!("{statement};"));
        lines.collect::<Vec<_>>().join("\n")
    };
    let mut text = String::new();
    for line in TEMPLATE.lines() {
        match line {
            "/* up */" => text.push_str(&lines(&change.up)),
            "/* down */" => text.push_str(&lines(&change.down)),
            line => text.push_str(line),
        }
        text.push('\n');
    }
    let written = fs::create_dir_all(folder).and_then(|()| fs::write(&path, text));
    let shown = path.display();
    written.map_err(|error| runtime(format!("Cannot write \"{shown}\": {error}")))?;
    Ok(path)
}

/// Without the statements for the table with the versions.
fn without_versions(migrations: &Migrations, statements: Vec<String>) -> Vec<String> {
    let table = migrations.configuration.table.name.to_lowercase();
    let statements = statements.into_iter();
    statements
        .filter(|statement| !statement.to_lowercase().contains(&table))
        .collect()
}

/// The schema without the tables that the application or the option hide.
fn visible(migrations: &Migrations, mut schema: Schema) -> std::result::Result<Schema, Exception> {
    let filter = migrations
        .connection
        .get_configuration()
        .get_schema_assets_filter();
    let names: Vec<_> = schema
        .get_tables()
        .iter()
        .map(|table| table.get_object_name())
        .collect::<std::result::Result<_, _>>()?;
    for name in names {
        if !filter(&name.to_string()) {
            schema = schema.edit().drop_table(&name).create()?;
        }
    }
    Ok(schema)
}

/// `DiffGenerator::generate()`: what changes the database to the schema of
/// the application.
pub async fn difference(migrations: &Migrations, tables: &Tables) -> Result<Change> {
    if let Some(only) = &tables.only {
        let pattern = Pcre::new(only.as_bytes()).map_err(|error| runtime(error.to_string()))?;
        let configuration = migrations.connection.get_configuration();
        let filter = move |name: &str| pattern.is_match(name.as_bytes()).unwrap_or(false);
        configuration.set_schema_assets_filter(std::sync::Arc::new(filter));
    }
    let wanted = (migrations.schema)().await?;
    let change = async {
        let connection = &migrations.connection;
        let manager = connection.create_schema_manager().await?;
        let platform = connection.get_database_platform().await?;
        let present = if tables.from_empty {
            let config = manager.create_schema_config().await?;
            Schema::new(Vec::new(), Vec::new(), Some(config), &[])?
        } else {
            manager.introspect_schema().await?
        };
        let wanted = visible(migrations, wanted)?;
        let config = ComparatorConfig::default().with_report_modified_indexes(false);
        let comparator = manager.create_comparator_with(config).await?;
        let up = comparator.compare_schemas(&present, &wanted)?;
        let down = comparator.compare_schemas(&wanted, &present)?;
        Ok::<_, Exception>(Change {
            up: without_versions(migrations, platform.get_alter_schema_sql(&up)?),
            down: without_versions(migrations, platform.get_alter_schema_sql(&down)?),
        })
    };
    let change = change.await.map_err(|error| dbal(&error))?;
    if change == Change::default() {
        return Err(no_changes());
    }
    Ok(change)
}

/// `SchemaDumper::dump()`: all tables of the database, without those that
/// match an expression.
pub async fn dump(migrations: &Migrations, without: &[String]) -> Result<Change> {
    let patterns = without.iter().map(|each| Pcre::new(each.as_bytes()));
    let patterns = patterns.collect::<std::result::Result<Vec<_>, _>>();
    let patterns = patterns.map_err(|error| runtime(error.to_string()))?;
    let hidden = |name: &str| {
        let mut patterns = patterns.iter();
        patterns.any(|each| each.is_match(name.as_bytes()).unwrap_or(false))
    };
    let change = async {
        let connection = &migrations.connection;
        let platform = connection.get_database_platform().await?;
        let manager = connection.create_schema_manager().await?;
        let schema = manager.introspect_schema().await?;
        let mut change = Change::default();
        for table in schema.get_tables() {
            let name = table.get_object_name()?;
            if hidden(&name.to_string()) {
                continue;
            }
            let up = platform.get_create_table_sql(table)?;
            change.up.extend(without_versions(migrations, up));
            let down = vec![platform.get_drop_table_sql(&name.to_sql(platform))];
            change.down.extend(without_versions(migrations, down));
        }
        Ok::<_, Exception>(change)
    };
    let change = change.await.map_err(|error| dbal(&error))?;
    if change.up.is_empty() {
        return Err(no_tables());
    }
    Ok(change)
}
