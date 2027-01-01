//! `CorruptedPathDetected`.
//!
//! Upstream: league/flysystem/src/CorruptedPathDetected.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"League\Flysystem\CorruptedPathDetected";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("RuntimeException")
        .implements(&[r"League\Flysystem\FilesystemException"])
        .method(
            "static forPath(string $path): CorruptedPathDetected",
            for_path,
        )
        .register();
}

/// `forPath()`.
fn for_path(_: &Value, args: &[Value]) -> Outcome {
    let path = &args[0];
    construct(
        r"League\Flysystem\CorruptedPathDetected",
        &[&php::concat(&[
            &Value::from("Corrupted path detected: "),
            path,
        ])?],
    )
}
