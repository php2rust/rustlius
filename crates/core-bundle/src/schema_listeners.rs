//! The listeners for the tables and the migrations of the shop.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/EventListener/PostgreSQLDefaultSchemaListener.php

use doctrine_migrations::event::{self, MigrationsVersionEventArgs};
use doctrine_migrations::plan::Direction;
use orm_listener::Listener;
use package_bundle::service::add_class;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_doctrine_dbal::Exception;
use php2rs_doctrine_dbal::schema::{AbstractSchemaManager as _, SchemaManager};
use php2rs_doctrine_orm::exception;
use php2rs_doctrine_orm::run_now::run_now;
use php2rs_doctrine_orm::tools::event::GenerateSchemaEventArgs;
use symfony_dependency_injection::class_metadata::ClassRegistry;

const DEFAULT_SCHEMA: &str =
    "Sylius\\Bundle\\CoreBundle\\EventListener\\PostgreSQLDefaultSchemaListener";
const TELEMETRY_INDEX: &str = "Sylius\\Telemetry\\EventListener\\TelemetryIndexSchemaListener";

/// The table that the telemetry of Sylius reads, and the index that it
/// adds there.
const TELEMETRY: (&str, &str) = ("sylius_order", "IDX_TELEMETRY_ORDER_STATS");

/// Marks a migration as done that is for another database, so that no list
/// shows it as new.
const MIGRATION_SKIP: &str = "Sylius\\Bundle\\CoreBundle\\EventListener\\MigrationSkipListener";

/// Gives the classes of the listeners their constructors.
pub(crate) fn register_classes(classes: &mut ClassRegistry) {
    add_class(classes, DEFAULT_SCHEMA, &[], |_| {
        Ok(Listener::new(DEFAULT_SCHEMA)
            .on("postGenerateSchema", add_schemas)
            .into_value())
    });
    add_class(classes, MIGRATION_SKIP, &[], |_| {
        Ok(Listener::new(MIGRATION_SKIP)
            .on(event::VERSION_SKIPPED, mark_as_done)
            .into_value())
    });
    add_class(classes, TELEMETRY_INDEX, &[], |_| {
        Ok(Listener::new(TELEMETRY_INDEX)
            .on("postGenerateSchema", keep_index)
            .into_value())
    });
}

/// PHP does this also in a dry run.
fn mark_as_done(args: &MigrationsVersionEventArgs) -> Result<(), Thrown> {
    if args.direction == Direction::Up && args.is_skipped {
        args.complete()?;
    }
    Ok(())
}

/// The schemas that a PostgreSQL database has already stay.
fn add_schemas(args: &GenerateSchemaEventArgs) -> Result<(), Thrown> {
    let connection = args.get_entity_manager().get_connection();
    let names = run_now(async {
        let manager = connection.create_schema_manager().await.map_err(thrown)?;
        if !matches!(manager, SchemaManager::PostgreSQL(_)) {
            return Ok(Vec::new());
        }
        manager.list_schema_names().await.map_err(thrown)
    })?;
    args.with_schema(|schema| {
        for name in names {
            if !schema.has_namespace(&name) {
                schema.create_namespace(&name).map_err(thrown)?;
            }
        }
        Ok(())
    })
}

/// The index that the telemetry of a Sylius shop added stays in the
/// database. This port has no telemetry, but it can use such a database.
fn keep_index(args: &GenerateSchemaEventArgs) -> Result<(), Thrown> {
    let (table, name) = TELEMETRY;
    if !args.with_schema(|schema| schema.has_table(table)) {
        return Ok(());
    }
    let connection = args.get_entity_manager().get_connection();
    let indexes = run_now(async {
        let manager = connection.create_schema_manager().await.map_err(thrown)?;
        manager.list_table_indexes(table).await.map_err(thrown)
    });
    // A database without the table, or no database at all.
    let Ok(indexes) = indexes else {
        return Ok(());
    };
    let Some(index) = indexes
        .values()
        .find(|index| index.get_name().eq_ignore_ascii_case(name))
    else {
        return Ok(());
    };
    args.with_schema(|schema| {
        let table = schema.get_table_mut(table).map_err(thrown)?;
        if !table.has_index(name) {
            table
                .add_index(
                    index.get_columns(),
                    Some(&index.get_name()),
                    index.get_flags(),
                    index.get_options().clone(),
                )
                .map_err(thrown)?;
        }
        Ok(())
    })
}

fn thrown(error: impl Into<Exception>) -> Thrown {
    exception::from_dbal(&error.into())
}
