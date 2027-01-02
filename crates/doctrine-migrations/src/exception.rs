//! Port of `src/Exception` and the other exceptions of the package.

use php2rs_compatibility_tools::value::Thrown;
use php2rs_doctrine_dbal::Exception;

const NAMESPACE: &str = "Doctrine\\Migrations";

fn new(class: &str, message: impl Into<String>, code: i64) -> Thrown {
    Thrown::new(format!("{NAMESPACE}\\{class}"), message.into(), code)
}

/// An exception of the database, with those that caused it.
pub fn dbal(exception: &Exception) -> Thrown {
    let message = exception.message().clone();
    let mut thrown = Thrown::new(exception.class(), message, exception.code());
    let previous = exception.previous();
    thrown.previous = previous.map(|previous| Box::new(dbal(previous)));
    thrown
}

pub fn runtime(message: impl Into<String>) -> Thrown {
    Thrown::new("RuntimeException", message.into(), 0)
}

pub fn class_not_found(version: &str) -> Thrown {
    let message = format!("Migration class \"{version}\" was not found?");
    new("Exception\\MigrationClassNotFound", message, 0)
}

pub fn unknown_version(version: &str) -> Thrown {
    let message = format!("Could not find migration version {version}");
    new("Exception\\UnknownMigrationVersion", message, 5)
}

pub fn already_exists(version: &str) -> Thrown {
    let message = format!("The version \"{version}\" already exists in the version table.");
    new(
        "Tools\\Console\\Exception\\VersionAlreadyExists",
        message,
        0,
    )
}

pub fn invalid_option(message: &str) -> Thrown {
    new("Tools\\Console\\Exception\\InvalidOptionUsage", message, 0)
}

pub fn not_initialized() -> Thrown {
    let message = "The metadata storage is not initialized, please run the \
                   sync-metadata-storage command to fix this issue.";
    new("Exception\\MetadataStorageError", message, 0)
}

pub fn not_up_to_date() -> Thrown {
    let message = "The metadata storage is not up to date, please run the \
                   sync-metadata-storage command to fix this issue.";
    new("Exception\\MetadataStorageError", message, 0)
}

pub fn no_changes() -> Thrown {
    let message = "No changes detected in your mapping information.";
    new("Generator\\Exception\\NoChangesDetected", message, 0)
}

/// Whether an error is that of [`no_changes`].
pub fn is_no_changes(error: &Thrown) -> bool {
    error.class.ends_with("\\NoChangesDetected")
}

/// The class of the error that ends a migration without a change.
pub const SKIP: &str = "Doctrine\\Migrations\\Exception\\SkipMigration";

pub fn skipped(reason: &str) -> Thrown {
    Thrown::new(SKIP, reason, 0)
}

/// `down()` of a migration that has none.
pub fn no_down(version: &str) -> Thrown {
    let message = format!("No down() migration implemented for \"{version}\"");
    new("Exception\\AbortMigration", message, 0)
}

/// `SchemaDumpRequiresNoMigrations`.
pub fn no_dump(namespace: &str) -> Thrown {
    let message = format!(
        "Delete any previous migrations in the namespace \"{namespace}\" before dumping your schema."
    );
    new(
        "Tools\\Console\\Exception\\SchemaDumpRequiresNoMigrations",
        message,
        0,
    )
}

/// The error of `DoctrineCommand::getNamespace()`.
pub fn no_path(namespace: &str) -> Thrown {
    let message = format!("Path not defined for the namespace \"{namespace}\"");
    Thrown::new("Exception", message, 0)
}

pub fn no_tables() -> Thrown {
    let message = "Your database schema does not contain any tables.";
    new("Exception\\NoTablesFound", message, 0)
}

pub fn rollup_failed(message: &str) -> Thrown {
    new("Exception\\RollupFailed", message, 0)
}

/// The migrations of this namespace are part of the program, so that a new file
/// there would have no effect.
pub fn inside_program(namespace: &str) -> Thrown {
    runtime(format!(
        "The migrations of the namespace \"{namespace}\" are inside the program. Use the option \
         \"--namespace\" with a namespace that has a folder."
    ))
}
