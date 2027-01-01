//! `SymbolicLinkEncountered`.
//!
//! Upstream: league/flysystem/src/SymbolicLinkEncountered.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"League\Flysystem\SymbolicLinkEncountered";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("RuntimeException")
        .implements(&[r"League\Flysystem\FilesystemException"])
        .property("private string $location")
        .getter("location(): string", "location")
        .method(
            "static atLocation(string $pathName): SymbolicLinkEncountered",
            at_location,
        )
        .register();
}

/// `atLocation()`.
fn at_location(_: &Value, args: &[Value]) -> Outcome {
    let path_name = &args[0];
    let e = construct(
        CLASS,
        &[&php::concat(&[
            &Value::from("Unsupported symbolic link encountered at location "),
            path_name,
        ])?],
    )?;
    e.set("location", path_name.clone())?;
    Ok(e)
}
