//! `PortableVisibilityConverter`.
//!
//! Upstream: league/flysystem/src/UnixVisibility/PortableVisibilityConverter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"League\Flysystem\UnixVisibility\PortableVisibilityConverter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"League\Flysystem\UnixVisibility\VisibilityConverter"])
        .property("private int $filePublic")
        .property("private int $filePrivate")
        .property("private int $directoryPublic")
        .property("private int $directoryPrivate")
        .property("private string $defaultForDirectories")
        .method(
            "__construct(\
                 int $filePublic = 420, int $filePrivate = 384, int $directoryPublic = 493, int \
                 $directoryPrivate = 448, string $defaultForDirectories = 'private')",
            constructor,
        )
        .method("forFile(string $visibility): int", for_file)
        .method("forDirectory(string $visibility): int", for_directory)
        .method("inverseForFile(int $visibility): string", inverse_for_file)
        .method(
            "inverseForDirectory(int $visibility): string",
            inverse_for_directory,
        )
        .method("defaultForDirectories(): int", default_for_directories)
        .method(
            "static fromArray(\
                 array $permissionMap, string $defaultForDirectories = 'private'): \
                 PortableVisibilityConverter",
            from_array,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("filePublic", args[0].clone())?;
    this.set("filePrivate", args[1].clone())?;
    this.set("directoryPublic", args[2].clone())?;
    this.set("directoryPrivate", args[3].clone())?;
    this.set("defaultForDirectories", args[4].clone())?;
    Ok(Value::Null)
}

/// `forFile()`.
fn for_file(this: &Value, args: &[Value]) -> Outcome {
    let visibility = &args[0];
    call_static(
        r"League\Flysystem\PortableVisibilityGuard",
        "guardAgainstInvalidInput",
        &[visibility],
    )?;
    Ok(if same(visibility, &Value::from("public")) {
        this.get("filePublic")?
    } else {
        this.get("filePrivate")?
    })
}

/// `forDirectory()`.
fn for_directory(this: &Value, args: &[Value]) -> Outcome {
    let visibility = &args[0];
    call_static(
        r"League\Flysystem\PortableVisibilityGuard",
        "guardAgainstInvalidInput",
        &[visibility],
    )?;
    Ok(if same(visibility, &Value::from("public")) {
        this.get("directoryPublic")?
    } else {
        this.get("directoryPrivate")?
    })
}

/// `inverseForFile()`.
fn inverse_for_file(this: &Value, args: &[Value]) -> Outcome {
    let visibility = &args[0];
    if same(visibility, &this.get("filePublic")?) {
        return Ok("public".into());
    } else if same(visibility, &this.get("filePrivate")?) {
        return Ok("private".into());
    }
    Ok("public".into())
}

/// `inverseForDirectory()`.
fn inverse_for_directory(this: &Value, args: &[Value]) -> Outcome {
    let visibility = &args[0];
    if same(visibility, &this.get("directoryPublic")?) {
        return Ok("public".into());
    } else if same(visibility, &this.get("directoryPrivate")?) {
        return Ok("private".into());
    }
    Ok("public".into())
}

/// `defaultForDirectories()`.
fn default_for_directories(this: &Value, _: &[Value]) -> Outcome {
    Ok(
        if same(&this.get("defaultForDirectories")?, &Value::from("public")) {
            this.get("directoryPublic")?
        } else {
            this.get("directoryPrivate")?
        },
    )
}

/// `fromArray()`.
fn from_array(_: &Value, args: &[Value]) -> Outcome {
    let permission_map = &args[0];
    let default_for_directories = &args[1];
    construct(
        r"League\Flysystem\UnixVisibility\PortableVisibilityConverter",
        &[
            &match permission_map
                .item(&Value::from("file"))?
                .item(&Value::from("public"))?
            {
                Value::Null => Value::from(420),
                value => value,
            },
            &match permission_map
                .item(&Value::from("file"))?
                .item(&Value::from("private"))?
            {
                Value::Null => Value::from(384),
                value => value,
            },
            &match permission_map
                .item(&Value::from("dir"))?
                .item(&Value::from("public"))?
            {
                Value::Null => Value::from(493),
                value => value,
            },
            &match permission_map
                .item(&Value::from("dir"))?
                .item(&Value::from("private"))?
            {
                Value::Null => Value::from(448),
                value => value,
            },
            default_for_directories,
        ],
    )
}
