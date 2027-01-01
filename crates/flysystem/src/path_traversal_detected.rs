//! `PathTraversalDetected`.
//!
//! Upstream: league/flysystem/src/PathTraversalDetected.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"League\Flysystem\PathTraversalDetected";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("RuntimeException")
        .implements(&[r"League\Flysystem\FilesystemException"])
        .property("private string $path")
        .getter("path(): string", "path")
        .method(
            "static forPath(string $path): PathTraversalDetected",
            for_path,
        )
        .register();
}

/// `forPath()`.
fn for_path(_: &Value, args: &[Value]) -> Outcome {
    let path = &args[0];
    let e = construct(
        r"League\Flysystem\PathTraversalDetected",
        &[&php::concat(&[
            &Value::from("Path traversal detected: "),
            path,
        ])?],
    )?;
    e.set("path", path.clone())?;
    Ok(e)
}
