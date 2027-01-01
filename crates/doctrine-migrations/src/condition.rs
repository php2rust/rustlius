//! When the statements of a migration run.
//!
//! In PHP a migration is a class, and its `up()` can look at the database.
//! In an SQL file the lines `platform` and `when` do this.
//!
//! Upstream: none

#![expect(
    clippy::future_not_send,
    reason = "the schema manager and the platforms of DBAL are not `Send`"
)]

use std::str::FromStr;

use php2rs_compatibility_tools::value::Thrown;
use php2rs_doctrine_dbal::schema::{AbstractSchemaManager as _, SchemaManager};
use php2rs_doctrine_dbal::{Connection, Exception};

use crate::exception::{dbal, runtime};
use crate::migration::{Migration, Steps};
use crate::{Migrations, Result};

/// The databases that a migration is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platform {
    /// `MySQL` and `MariaDB`.
    MySql,
    PostgreSql,
    Sqlite,
}

impl Platform {
    /// The name that a message shows.
    const fn name(self) -> &'static str {
        match self {
            Self::MySql => "MySQL",
            Self::PostgreSql => "PostgreSQL",
            Self::Sqlite => "SQLite",
        }
    }

    async fn is_of(self, connection: &Connection) -> std::result::Result<bool, Exception> {
        let manager = connection.create_schema_manager().await?;
        Ok(match self {
            Self::MySql => matches!(manager, SchemaManager::MySQL(_)),
            Self::PostgreSql => matches!(manager, SchemaManager::PostgreSQL(_)),
            Self::Sqlite => matches!(manager, SchemaManager::SQLite(_)),
        })
    }
}

impl FromStr for Platform {
    type Err = Thrown;

    fn from_str(name: &str) -> Result<Self> {
        match name {
            "mysql" => Ok(Self::MySql),
            "postgresql" => Ok(Self::PostgreSql),
            "sqlite" => Ok(Self::Sqlite),
            name => Err(runtime(format!(
                "Unknown platform \"{name}\": use mysql, postgresql or sqlite."
            ))),
        }
    }
}

/// What has to be true for the statements after a line `when`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Condition {
    /// The line starts with `no`.
    is_not: bool,
    fact: Fact,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Fact {
    /// `table NAME`: the database has the table.
    Table(String),
    /// `index TABLE.NAME`: the table has the index.
    Index(String, String),
    /// `env NAME|NAME contains TEXT`: one of the variables has the text.
    Environment(Vec<String>, String),
}

impl FromStr for Condition {
    type Err = Thrown;

    fn from_str(line: &str) -> Result<Self> {
        let (is_not, rest) = line
            .strip_prefix("no ")
            .map_or((false, line), |rest| (true, rest));
        let words: Vec<&str> = rest.split_whitespace().collect();
        let fact = match words.as_slice() {
            ["table", name] => Some(Fact::Table((*name).to_owned())),
            ["index", name] => name
                .split_once('.')
                .map(|(table, index)| Fact::Index(table.to_owned(), index.to_owned())),
            ["env", names, "contains", text] => Some(Fact::Environment(
                names.split('|').map(ToOwned::to_owned).collect(),
                (*text).to_owned(),
            )),
            _ => None,
        };
        let fact =
            fact.ok_or_else(|| runtime(format!("Unknown condition \"{line}\" in a migration.")))?;
        Ok(Self { is_not, fact })
    }
}

impl Condition {
    async fn is_true(&self, migrations: &Migrations) -> std::result::Result<bool, Exception> {
        let manager = migrations.connection.create_schema_manager().await?;
        let found = match &self.fact {
            Fact::Table(name) => manager.tables_exist(&[name.as_str()]).await?,
            Fact::Index(table, name) => manager
                .list_table_indexes(table)
                .await?
                .values()
                .any(|index| index.get_name().eq_ignore_ascii_case(name)),
            Fact::Environment(names, text) => names.iter().any(|name| {
                (migrations.configuration.environment)(name)
                    .is_some_and(|value| value.contains(text.as_str()))
            }),
        };
        Ok(found != self.is_not)
    }
}

impl Migration {
    /// `skipIf()` of `preUp()` and `preDown()`: why the migration does not
    /// run on this database.
    pub(crate) async fn reason_to_skip(&self, migrations: &Migrations) -> Result<Option<String>> {
        let Some(platform) = self.platform else {
            return Ok(None);
        };
        let is_same = platform.is_of(&migrations.connection).await;
        let name = platform.name();
        Ok((!is_same.map_err(|error| dbal(&error))?)
            .then(|| format!("This migration can only be executed on '{name}'.")))
    }
}

impl Steps {
    /// The statements whose conditions are true now.
    pub(crate) async fn statements(&self, migrations: &Migrations) -> Result<Vec<String>> {
        let mut all = Vec::new();
        'blocks: for block in &self.blocks {
            for condition in &block.conditions {
                let is_true = condition.is_true(migrations).await;
                if !is_true.map_err(|error| dbal(&error))? {
                    continue 'blocks;
                }
            }
            all.extend(block.statements.iter().cloned());
        }
        Ok(all)
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::{Condition, Fact};

    #[rstest]
    #[case::table("table media", false, Fact::Table("media".to_owned()))]
    #[case::no_table("no table media", true, Fact::Table("media".to_owned()))]
    #[case::index("index media.X", false, Fact::Index("media".to_owned(), "X".to_owned()))]
    #[case::variable(
        "env A|B contains doctrine",
        false,
        Fact::Environment(vec!["A".to_owned(), "B".to_owned()], "doctrine".to_owned())
    )]
    fn reads_a_condition(#[case] line: &str, #[case] is_not: bool, #[case] fact: Fact) {
        let found: Condition = line.parse().expect("a condition");
        assert_eq!(found, Condition { is_not, fact });
    }

    #[rstest]
    #[case::unknown("column a")]
    #[case::index_without_table("index a")]
    #[case::nothing("")]
    fn refuses_other_lines(#[case] line: &str) {
        let error = line.parse::<Condition>().expect_err("no condition");
        assert_eq!(
            error.message.to_string_lossy(),
            format!("Unknown condition \"{line}\" in a migration.")
        );
    }
}
