//! Port of `Metadata/Storage/TableMetadataStorage.php`: the table with the
//! versions that were run.

#![expect(
    clippy::future_not_send,
    reason = "the schema manager and the platforms of DBAL are not `Send`"
)]

use php2rs_compatibility_tools::date::DateTimeImmutable;
use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value, php_array};
use php2rs_doctrine_dbal::schema::name::{OptionallyQualifiedName, UnqualifiedName};
use php2rs_doctrine_dbal::schema::{
    AbstractSchemaManager, Column, ComparatorConfig, PrimaryKeyConstraint, Table, TableDiff,
};
use php2rs_doctrine_dbal::{Connection, Exception, ParameterTypes};

use crate::Result;
use crate::exception::{dbal, not_initialized, not_up_to_date};
use crate::plan::Direction;

/// `TableMetadataStorageConfiguration`: the table with the versions, and the
/// names of its columns.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableConfiguration {
    pub name: String,
    pub version: String,
    /// The length of the column with the versions.
    pub version_length: i64,
    pub executed_at: String,
    pub execution_time: String,
}

impl Default for TableConfiguration {
    fn default() -> Self {
        Self {
            name: "doctrine_migration_versions".to_owned(),
            version: "version".to_owned(),
            version_length: 191,
            executed_at: "executed_at".to_owned(),
            execution_time: "execution_time".to_owned(),
        }
    }
}

/// `ExecutedMigration`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Executed {
    pub version: String,
    /// When it was run, as the database gives it.
    pub at: Option<String>,
    /// The time that it took, in milliseconds.
    pub time: Option<i64>,
}

/// `ExecutionResult`: what the table keeps of a migration.
#[derive(Clone, Copy, Debug)]
pub struct Outcome<'a> {
    pub version: &'a str,
    pub direction: Direction,
    pub duration: Duration,
}

/// What is known of the time of a migration.
#[derive(Clone, Copy, Debug)]
pub enum Duration {
    /// It did not run, as with `migrations:version --add`.
    NotRun,
    /// It has a date, but not the time that it took.
    Unknown,
    Milliseconds(i64),
}

#[derive(Clone, Copy, Debug)]
pub struct Storage<'a> {
    pub connection: &'a Connection,
    pub table: &'a TableConfiguration,
}

fn text(value: Option<&Value>) -> Option<String> {
    let value = value.filter(|value| !value.is_null())?;
    Some(value.to_php_string()?.to_string_lossy().into_owned())
}

fn now() -> String {
    DateTimeImmutable::now().format("Y-m-d H:i:s")
}

impl Storage<'_> {
    /// `getExpectedTable()`.
    fn expected(&self) -> std::result::Result<Table, Exception> {
        let column = |name: &str, kind: &str| {
            let editor = Column::editor().set_name(UnqualifiedName::unquoted(name)?);
            Ok::<_, Exception>(editor.set_type_name(kind))
        };
        let version = column(&self.table.version, "string")?.set_not_null(true);
        let key = PrimaryKeyConstraint::editor()
            .set_unquoted_column_names(&[self.table.version.as_str()]);
        Table::editor()
            .set_name(OptionallyQualifiedName::unquoted(&self.table.name, None)?)
            .add_column(
                version
                    .set_length(Some(self.table.version_length))
                    .create()?,
            )
            .add_column(
                column(&self.table.executed_at, "datetime_immutable")?
                    .set_not_null(false)
                    .create()?,
            )
            .add_column(
                column(&self.table.execution_time, "integer")?
                    .set_not_null(false)
                    .create()?,
            )
            .add_primary_key_constraint(key.create()?)
            .create()
    }

    async fn exists(&self) -> std::result::Result<bool, Exception> {
        let schema = self.connection.create_schema_manager().await?;
        schema.tables_exist(&[self.table.name.as_str()]).await
    }

    /// `needsUpdate()`: what is different from the table of this version.
    async fn difference(&self) -> std::result::Result<Option<TableDiff>, Exception> {
        let schema = self.connection.create_schema_manager().await?;
        let config = ComparatorConfig::default().with_report_modified_indexes(false);
        let comparator = schema.create_comparator_with(config).await?;
        let current = schema
            .introspect_table_by_unquoted_name(&self.table.name, None)
            .await?;
        let difference = comparator.compare_tables(&current, &self.expected()?)?;
        Ok((!difference.is_empty()).then_some(difference))
    }

    /// `checkInitialization()`.
    async fn check(&self) -> Result<()> {
        if !self.exists().await.map_err(|error| dbal(&error))? {
            return Err(not_initialized());
        }
        let difference = self.difference().await.map_err(|error| dbal(&error))?;
        difference.map_or(Ok(()), |_| Err(not_up_to_date()))
    }

    /// `ensureInitialized()`: makes the table, or changes that of an older
    /// version of the package.
    pub async fn initialize(&self) -> Result<()> {
        let made = async {
            let schema = self.connection.create_schema_manager().await?;
            if !self.exists().await? {
                return schema.create_table(&self.expected()?).await;
            }
            match self.difference().await? {
                Some(difference) => schema.alter_table(&difference).await,
                None => Ok(()),
            }
        };
        made.await.map_err(|error| dbal(&error))
    }

    /// `getExecutedMigrations()`.
    pub async fn executed(&self) -> Result<Vec<Executed>> {
        if !self.exists().await.map_err(|error| dbal(&error))? {
            return Ok(Vec::new());
        }
        self.check().await?;
        let query = format!("SELECT * FROM {}", self.table.name);
        let (parameters, types) = (PhpArray::new(), ParameterTypes::new());
        let rows = self
            .connection
            .fetch_all_associative(&query, &parameters, &types);
        let rows = rows.await.map_err(|error| dbal(&error))?;
        let executed: Vec<Executed> = rows
            .iter()
            .map(|row| Executed {
                version: text(row.get(&Key::from(self.table.version.as_str()))).unwrap_or_default(),
                at: text(row.get(&Key::from(self.table.executed_at.as_str())))
                    .filter(|at| !at.is_empty()),
                time: text(row.get(&Key::from(self.table.execution_time.as_str())))
                    .and_then(|time| time.parse().ok()),
            })
            .collect();
        Ok(executed)
    }

    /// `complete()`: writes that a migration was run.
    pub async fn complete(&self, outcome: &Outcome<'_>) -> Result<()> {
        self.check().await?;
        let types = ParameterTypes::new();
        let done = async {
            if outcome.direction == Direction::Down {
                let criteria = php_array![self.table.version.as_str() => outcome.version];
                return self
                    .connection
                    .delete(&self.table.name, &criteria, &types)
                    .await;
            }
            let row = php_array![
                self.table.version.as_str() => outcome.version,
                self.table.executed_at.as_str() => match outcome.duration {
                    Duration::NotRun => Value::Null,
                    Duration::Unknown | Duration::Milliseconds(_) => now().into(),
                },
                self.table.execution_time.as_str() => match outcome.duration {
                    Duration::NotRun | Duration::Unknown => Value::Null,
                    Duration::Milliseconds(time) => time.into(),
                },
            ];
            self.connection.insert(&self.table.name, &row, &types).await
        };
        done.await.map(|_| ()).map_err(|error| dbal(&error))
    }

    /// `getSql()`: what [`Self::complete`] does, as statements for a file.
    pub async fn sql(&self, outcome: &Outcome<'_>) -> Result<Vec<String>> {
        let Outcome { version, .. } = outcome;
        let quote = async |text: &str| {
            let quoted = self.connection.quote(text.as_bytes()).await;
            let quoted = quoted.map_err(|error| dbal(&error))?;
            Ok::<_, Thrown>(quoted.to_string_lossy().into_owned())
        };
        let name = quote(version).await?;
        let TableConfiguration {
            name: table,
            version: version_column,
            executed_at,
            execution_time,
            ..
        } = self.table;
        let statement = match outcome.direction {
            Direction::Down => format!("DELETE FROM {table} WHERE {version_column} = {name}"),
            Direction::Up => format!(
                "INSERT INTO {table} ({version_column}, {executed_at}, {execution_time}) \
                 VALUES ({name}, {}, 0)",
                quote(&now()).await?
            ),
        };
        let comment = format!("-- Version {version} update table metadata");
        Ok(vec![comment, statement])
    }

    /// `reset()`: forgets all versions.
    pub async fn reset(&self) -> Result<()> {
        self.check().await?;
        let statement = format!("DELETE FROM {} WHERE 1 = 1", self.table.name);
        let (parameters, types) = (PhpArray::new(), ParameterTypes::new());
        let done = self
            .connection
            .execute_statement(&statement, &parameters, &types);
        done.await.map(|_| ()).map_err(|error| dbal(&error))
    }
}

/// The name of the database, without the schema of the platform.
pub async fn database_name(connection: &Connection) -> Result<Option<String>> {
    let name = connection.get_database().await;
    let name = name.map_err(|error| dbal(&error))?;
    Ok(text(name.as_ref()).filter(|name| !name.is_empty()))
}
