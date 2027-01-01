//! `FileAttributes`.
//!
//! Upstream: league/flysystem/src/FileAttributes.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"League\Flysystem\FileAttributes";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"League\Flysystem\StorageAttributes",
            "ArrayAccess",
            "JsonSerializable",
        ])
        .uses(crate::proxy_array_access::proxy_array_access)
        .property("private string $type = 'file'")
        .property("private string $path")
        .property("private ?int $fileSize")
        .property("private ?string $visibility")
        .property("private ?int $lastModified")
        .property("private ?string $mimeType")
        .property("private array $extraMetadata")
        .method(
            "__construct(\
                 string $path, ?int $fileSize = null, ?string $visibility = null, ?int \
                 $lastModified = null, ?string $mimeType = null, array $extraMetadata = [])",
            constructor,
        )
        .getter("type(): string", "type")
        .getter("path(): string", "path")
        .getter("fileSize(): ?int", "fileSize")
        .getter("visibility(): ?string", "visibility")
        .getter("lastModified(): ?int", "lastModified")
        .getter("mimeType(): ?string", "mimeType")
        .getter("extraMetadata(): array", "extraMetadata")
        .method("isFile(): bool", is_file)
        .method("isDir(): bool", is_dir)
        .method("withPath(string $path): self", with_path)
        .method("static fromArray(array $attributes): self", from_array)
        .method("jsonSerialize(): array", json_serialize)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("path", args[0].clone())?;
    this.set("fileSize", args[1].clone())?;
    this.set("visibility", args[2].clone())?;
    this.set("lastModified", args[3].clone())?;
    this.set("mimeType", args[4].clone())?;
    this.set("extraMetadata", args[5].clone())?;
    this.set(
        "path",
        php::ltrim(&[&this.get("path")?, &Value::from("/")])?,
    )?;
    Ok(Value::Null)
}

/// `isFile()`.
fn is_file(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(true))
}

/// `isDir()`.
fn is_dir(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(false))
}

/// `withPath()`.
fn with_path(this: &Value, args: &[Value]) -> Outcome {
    let path = &args[0];
    let clone = php::clone(this)?;
    clone.set("path", path.clone())?;
    Ok(clone)
}

/// `fromArray()`.
fn from_array(_: &Value, args: &[Value]) -> Outcome {
    let attributes = &args[0];
    construct(
        r"League\Flysystem\FileAttributes",
        &[
            &attributes.item(&Value::from("path"))?,
            &match attributes.item(&Value::from("file_size"))? {
                Value::Null => Value::Null,
                value => value,
            },
            &match attributes.item(&Value::from("visibility"))? {
                Value::Null => Value::Null,
                value => value,
            },
            &match attributes.item(&Value::from("last_modified"))? {
                Value::Null => Value::Null,
                value => value,
            },
            &match attributes.item(&Value::from("mime_type"))? {
                Value::Null => Value::Null,
                value => value,
            },
            &match attributes.item(&Value::from("extra_metadata"))? {
                Value::Null => Value::from(PhpArray::new()),
                value => value,
            },
        ],
    )
}

/// `jsonSerialize()`.
fn json_serialize(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(
        php_array!["type" => "file", "path" => this.get("path")?, "file_size" => this.get("fileSize")?, "visibility" => this.get("visibility")?, "last_modified" => this.get("lastModified")?, "mime_type" => this.get("mimeType")?, "extra_metadata" => this.get("extraMetadata")?],
    ))
}
