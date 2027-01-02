//! Migrations that Rust code writes.
//!
//! An SQL file is enough for most migrations. Code is for those that compare
//! the tables of the database, or that change data. [`register`] gives the
//! version its code, and the commands find it when its namespace is in the
//! configuration (`migrations_paths`), as PHP finds the class.
//!
//! Port of `AbstractMigration.php`, `Provider/DBALSchemaDiffProvider.php` and
//! `Provider/LazySchemaDiffProvider.php`.

#![expect(
    clippy::future_not_send,
    reason = "the schema manager and the platforms of DBAL are not `Send`"
)]

use std::collections::BTreeMap;
use std::fmt;
use std::pin::Pin;
use std::sync::{Arc, PoisonError, RwLock};

use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_doctrine_dbal::schema::{AbstractSchemaManager as _, ComparatorConfig, Schema};
use php2rs_doctrine_dbal::{Connection, Exception};

/// The error of a statement or of a schema, as `up()` and `down()` give it.
pub use crate::exception::dbal as thrown;
use crate::exception::{SKIP, dbal, no_down, skipped};
use crate::migration::Migration;
use crate::{Migrations, Result};

/// What a direction of a migration does.
pub type Work<'a> = Pin<Box<dyn Future<Output = Result<()>> + 'a>>;

/// `AbstractMigration`.
pub trait Code: Send + Sync {
    /// `getDescription()`.
    fn description(&self) -> String {
        String::new()
    }

    /// `isTransactional()`.
    fn is_transactional(&self) -> bool {
        true
    }

    /// `up()`.
    fn up<'a>(&'a self, change: &'a mut Change<'_>) -> Work<'a>;

    /// `down()`.
    fn down<'a>(&'a self, change: &'a mut Change<'_>) -> Work<'a> {
        Box::pin(async { Err(no_down(change.version)) })
    }
}

/// The code of a version, which two equal migrations share.
#[derive(Clone)]
pub struct Shared(pub Arc<dyn Code>);

impl fmt::Debug for Shared {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Shared")
            .field(&self.0.description())
            .finish()
    }
}

impl PartialEq for Shared {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for Shared {}

/// `skipIf()`: the error that ends the migration without a change.
///
/// # Errors
///
/// `SkipMigration` when `condition` is true.
pub fn skip_if(condition: bool, reason: &str) -> Result<()> {
    if condition {
        return Err(skipped(reason));
    }
    Ok(())
}

/// The code of each version.
static REGISTERED: RwLock<BTreeMap<String, Shared>> = RwLock::new(BTreeMap::new());

/// Gives the version, such as `App\Migrations\Version20260102030405`, its
/// code.
pub fn register(version: &str, code: impl Code + 'static) {
    REGISTERED
        .write()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(version.to_owned(), Shared(Arc::new(code)));
}

/// The migrations of a namespace that have code.
pub(crate) fn of_namespace(namespace: &str) -> Vec<Migration> {
    let registered = REGISTERED.read().unwrap_or_else(PoisonError::into_inner);
    let in_namespace = |version: &str| {
        version
            .strip_prefix(namespace)
            .is_some_and(|name| name.starts_with('\\'))
    };
    registered
        .iter()
        .filter(|(version, _)| in_namespace(version))
        .map(|(version, code)| Migration::of_code(version, code))
        .collect()
}

/// What a migration sees of the database, and what it changes.
pub struct Change<'a> {
    migrations: &'a Migrations,
    version: &'a str,
    /// The tables now and the tables that the migration wants. They are read
    /// when the migration asks for them.
    schemas: Option<(Schema, Schema)>,
    statements: Vec<String>,
}

impl fmt::Debug for Change<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Change")
            .field("version", &self.version)
            .field("statements", &self.statements)
            .finish_non_exhaustive()
    }
}

impl<'a> Change<'a> {
    pub(crate) fn new(
        migrations: &'a Migrations,
        version: &'a str,
        schema: Option<Schema>,
    ) -> Self {
        Self {
            migrations,
            version,
            schemas: schema.map(|schema| (schema.clone(), schema)),
            statements: Vec::new(),
        }
    }

    /// `$this->connection`: statements on it run at once, also in a dry run,
    /// as in PHP.
    pub const fn connection(&self) -> &Arc<Connection> {
        &self.migrations.connection
    }

    /// The schema that `up()` and `down()` get: what the migration changes in
    /// it becomes statements.
    ///
    /// # Errors
    ///
    /// When the database does not give its tables.
    pub async fn schema(&mut self) -> Result<&mut Schema> {
        let schemas = if let Some(schemas) = self.schemas.take() {
            schemas
        } else {
            let manager = self.migrations.connection.create_schema_manager().await;
            let manager = manager.map_err(|error| dbal(&error))?;
            let present = manager.introspect_schema().await;
            let present = present.map_err(|error| dbal(&error))?;
            let wanted = present.clone();
            (present, wanted)
        };
        Ok(&mut self.schemas.insert(schemas).1)
    }

    /// `addSql()`.
    pub fn add_sql(&mut self, statement: impl Into<String>) {
        self.statements.push(statement.into());
    }

    /// The object that the service `MigrationFactory` makes for this version,
    /// when the version is also a PHP-style class. An application decorates
    /// this service to give its migrations more than the connection.
    ///
    /// # Errors
    ///
    /// What the service throws.
    pub fn object(&self) -> Result<Value> {
        let Some(factory) = self.migrations.configuration.factory.as_ref() else {
            return Ok(Value::Null);
        };
        factory(self.version)
    }

    /// `getSql()` and `getSqlDiffToMigrate()`, with the schema that the
    /// migration wants.
    pub(crate) async fn into_statements(self) -> Result<(Vec<String>, Option<Schema>)> {
        let mut statements = self.statements;
        let Some((present, wanted)) = self.schemas else {
            return Ok((statements, None));
        };
        let difference = difference(self.migrations, &present, &wanted).await;
        statements.extend(difference.map_err(|error| dbal(&error))?);
        Ok((statements, Some(wanted)))
    }
}

/// The statements that change the tables of `present` to those of `wanted`.
async fn difference(
    migrations: &Migrations,
    present: &Schema,
    wanted: &Schema,
) -> std::result::Result<Vec<String>, Exception> {
    let connection = &migrations.connection;
    let manager = connection.create_schema_manager().await?;
    let config = ComparatorConfig::default().with_report_modified_indexes(false);
    let comparator = manager.create_comparator_with(config).await?;
    let difference = comparator.compare_schemas(present, wanted)?;
    let platform = connection.get_database_platform().await?;
    platform.get_alter_schema_sql(&difference)
}

/// Whether the error is that of [`Change::skip_if`].
pub(crate) fn is_skip(error: &Thrown) -> bool {
    error.class == SKIP
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::{Change, Code, Work, of_namespace, register};

    struct Empty;

    impl Code for Empty {
        fn up<'a>(&'a self, _: &'a mut Change<'_>) -> Work<'a> {
            Box::pin(async { Ok(()) })
        }
    }

    #[rstest]
    #[case::its_versions("Test\\First", &["Test\\First\\Version1", "Test\\First\\Version2"])]
    #[case::not_a_longer_name("Test\\Fir", &[])]
    #[case::other("Test\\Second", &["Test\\Second\\Version1"])]
    fn a_namespace_has_its_versions(#[case] namespace: &str, #[case] expected: &[&str]) {
        for version in ["First\\Version2", "First\\Version1", "Second\\Version1"] {
            register(&format!("Test\\{version}"), Empty);
        }
        let found = of_namespace(namespace);
        let versions: Vec<&str> = found.iter().map(|each| each.version.as_str()).collect();
        assert_eq!(versions, expected);
    }
}
