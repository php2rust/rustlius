//! `FlysystemFilesystemAdapter`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Filesystem/Adapter/FlysystemFilesystemAdapter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Filesystem\Adapter\FlysystemFilesystemAdapter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Core\Filesystem\Adapter\FilesystemAdapterInterface"])
        .import(&[r"League\Flysystem\FilesystemOperator"])
        .property("private FilesystemOperator $filesystem")
        .method("__construct(FilesystemOperator $filesystem)", constructor)
        .method("has(string $location): bool", has)
        .method("write(string $location, string $content): void", write)
        .method("delete(string $location): void", delete)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("filesystem", args[0].clone())?;
    Ok(Value::Null)
}

/// `has()`.
fn has(this: &Value, args: &[Value]) -> Outcome {
    let location = &args[0];
    this.get("filesystem")?.call("fileExists", &[location])
}

/// `write()`.
fn write(this: &Value, args: &[Value]) -> Outcome {
    let location = &args[0];
    let content = &args[1];
    this.get("filesystem")?
        .call("write", &[location, content])?;
    Ok(Value::Null)
}

/// `delete()`.
fn delete(this: &Value, args: &[Value]) -> Outcome {
    let location = &args[0];
    if !this.call("has", &[location])?.is_truthy() {
        return Err(php::exception(
            r"Sylius\Component\Core\Filesystem\Exception\FileNotFoundException",
            &[location],
        )?);
    }
    this.get("filesystem")?.call("delete", &[location])?;
    Ok(Value::Null)
}
