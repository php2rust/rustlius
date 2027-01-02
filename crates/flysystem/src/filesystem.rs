//! `Filesystem`.
//!
//! Upstream: league/flysystem/src/Filesystem.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"League\Flysystem\Filesystem";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"League\Flysystem\FilesystemOperator",
            r"League\Flysystem\FilesystemWriter",
            r"League\Flysystem\FilesystemReader",
        ])
        .import(&[
            "DateTimeInterface",
            "Generator",
            r"League\Flysystem\UrlGeneration\PublicUrlGenerator",
            r"League\Flysystem\UrlGeneration\TemporaryUrlGenerator",
        ])
        .property("private Config $config")
        .property("private PathNormalizer $pathNormalizer")
        .property("private FilesystemAdapter $adapter")
        .property("private ?PublicUrlGenerator $publicUrlGenerator")
        .property("private ?TemporaryUrlGenerator $temporaryUrlGenerator")
        .method(
            "__construct(\
                 FilesystemAdapter $adapter, array $config = [], ?PathNormalizer \
                 $pathNormalizer = null, ?PublicUrlGenerator $publicUrlGenerator = null, \
                 ?TemporaryUrlGenerator $temporaryUrlGenerator = null)",
            constructor,
        )
        .method("fileExists(string $location): bool", file_exists)
        .method("directoryExists(string $location): bool", directory_exists)
        .method("has(string $location): bool", has)
        .method(
            "write(string $location, string $contents, array $config = []): void",
            write,
        )
        .method("read(string $location): string", read)
        .method("delete(string $location): void", delete)
        .method("deleteDirectory(string $location): void", delete_directory)
        .method(
            "createDirectory(string $location, array $config = []): void",
            create_directory,
        )
        .method(
            "listContents(string $location, bool $deep = false): DirectoryListing",
            list_contents,
        )
        .method(
            "private pipeListing(string $location, bool $deep, iterable $listing): Generator",
            pipe_listing,
        )
        .method(
            "move(string $source, string $destination, array $config = []): void",
            move_,
        )
        .method(
            "copy(string $source, string $destination, array $config = []): void",
            copy,
        )
        .method("lastModified(string $path): int", last_modified)
        .method("fileSize(string $path): int", file_size)
        .method(
            "setVisibility(string $path, string $visibility): void",
            set_visibility,
        )
        .method("visibility(string $path): string", visibility)
        .method(
            "private resolveConfigForMoveAndCopy(array $config): Config",
            resolve_config_for_move_and_copy,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("adapter", args[0].clone())?;
    this.set("publicUrlGenerator", args[3].clone())?;
    this.set("temporaryUrlGenerator", args[4].clone())?;
    let config = &args[1];
    let path_normalizer = &args[2];
    this.set("config", construct(r"League\Flysystem\Config", &[config])?)?;
    this.set(
        "pathNormalizer",
        match path_normalizer.clone() {
            Value::Null => construct(
                r"League\Flysystem\WhitespacePathNormalizer",
                &[&this.get("config")?.call(
                    "get",
                    &[
                        &Value::from("allow_relative_path_traversal"),
                        &Value::from(true),
                    ],
                )?],
            )?,
            value => value,
        },
    )?;
    Ok(Value::Null)
}

/// `fileExists()`.
fn file_exists(this: &Value, args: &[Value]) -> Outcome {
    let location = &args[0];
    this.get("adapter")?.call(
        "fileExists",
        &[&this
            .get("pathNormalizer")?
            .call("normalizePath", &[location])?],
    )
}

/// `directoryExists()`.
fn directory_exists(this: &Value, args: &[Value]) -> Outcome {
    let location = &args[0];
    this.get("adapter")?.call(
        "directoryExists",
        &[&this
            .get("pathNormalizer")?
            .call("normalizePath", &[location])?],
    )
}

/// `has()`.
fn has(this: &Value, args: &[Value]) -> Outcome {
    let location = &args[0];
    let path = this
        .get("pathNormalizer")?
        .call("normalizePath", &[location])?;
    Ok(Value::from(
        this.get("adapter")?
            .call("fileExists", &[&path])?
            .is_truthy()
            || this
                .get("adapter")?
                .call("directoryExists", &[&path])?
                .is_truthy(),
    ))
}

/// `write()`.
fn write(this: &Value, args: &[Value]) -> Outcome {
    let location = &args[0];
    let contents = &args[1];
    let config = &args[2];
    this.get("adapter")?.call(
        "write",
        &[
            &this
                .get("pathNormalizer")?
                .call("normalizePath", &[location])?,
            contents,
            &this.get("config")?.call("extend", &[config])?,
        ],
    )?;
    Ok(Value::Null)
}

/// `read()`.
fn read(this: &Value, args: &[Value]) -> Outcome {
    let location = &args[0];
    this.get("adapter")?.call(
        "read",
        &[&this
            .get("pathNormalizer")?
            .call("normalizePath", &[location])?],
    )
}

/// `delete()`.
fn delete(this: &Value, args: &[Value]) -> Outcome {
    let location = &args[0];
    this.get("adapter")?.call(
        "delete",
        &[&this
            .get("pathNormalizer")?
            .call("normalizePath", &[location])?],
    )?;
    Ok(Value::Null)
}

/// `deleteDirectory()`.
fn delete_directory(this: &Value, args: &[Value]) -> Outcome {
    let location = &args[0];
    this.get("adapter")?.call(
        "deleteDirectory",
        &[&this
            .get("pathNormalizer")?
            .call("normalizePath", &[location])?],
    )?;
    Ok(Value::Null)
}

/// `createDirectory()`.
fn create_directory(this: &Value, args: &[Value]) -> Outcome {
    let location = &args[0];
    let config = &args[1];
    this.get("adapter")?.call(
        "createDirectory",
        &[
            &this
                .get("pathNormalizer")?
                .call("normalizePath", &[location])?,
            &this.get("config")?.call("extend", &[config])?,
        ],
    )?;
    Ok(Value::Null)
}

/// `listContents()`.
fn list_contents(this: &Value, args: &[Value]) -> Outcome {
    let location = &args[0];
    let deep = &args[1];
    let path = this
        .get("pathNormalizer")?
        .call("normalizePath", &[location])?;
    let listing = this.get("adapter")?.call("listContents", &[&path, deep])?;
    construct(
        r"League\Flysystem\DirectoryListing",
        &[&this.call("pipeListing", &[location, deep, &listing])?],
    )
}

/// `pipeListing()`.
fn pipe_listing(_: &Value, args: &[Value]) -> Outcome {
    let location = &args[0];
    let deep = &args[1];
    let listing = &args[2];
    let mut items = PhpArray::new();
    match php::attempt(|| {
        for (_, item) in listing.pairs()? {
            items.push(item).ok();
        }
        Ok(())
    }) {
        Ok(()) => {}
        Err(thrown) if php::is_thrown(&thrown, &["Throwable"]) => {
            let exception = php::caught(thrown);
            return Err(php::to_thrown(&call_static(
                r"League\Flysystem\UnableToListContents",
                "atLocation",
                &[location, deep, &exception],
            )?));
        }
        Err(thrown) => return Err(thrown),
    }
    Ok(Value::Null)
}

/// `move()`.
fn move_(this: &Value, args: &[Value]) -> Outcome {
    let source = &args[0];
    let destination = &args[1];
    let mut config = args[2].clone();
    config = this.call("resolveConfigForMoveAndCopy", &[&config])?;
    let from = this
        .get("pathNormalizer")?
        .call("normalizePath", &[source])?;
    let to = this
        .get("pathNormalizer")?
        .call("normalizePath", &[destination])?;
    if same(&from, &to) {
        let resolution_strategy = config.call(
            "get",
            &[
                &Value::from("move_destination_same_as_source"),
                &Value::from("try"),
            ],
        )?;
        if same(&resolution_strategy, &Value::from("fail")) {
            return Err(php::to_thrown(&call_static(
                r"League\Flysystem\UnableToMoveFile",
                "sourceAndDestinationAreTheSame",
                &[source, destination],
            )?));
        } else if same(&resolution_strategy, &Value::from("ignore")) {
            return Ok(Value::Null);
        }
    }
    this.get("adapter")?.call("move", &[&from, &to, &config])?;
    Ok(Value::Null)
}

/// `copy()`.
fn copy(this: &Value, args: &[Value]) -> Outcome {
    let source = &args[0];
    let destination = &args[1];
    let mut config = args[2].clone();
    config = this.call("resolveConfigForMoveAndCopy", &[&config])?;
    let from = this
        .get("pathNormalizer")?
        .call("normalizePath", &[source])?;
    let to = this
        .get("pathNormalizer")?
        .call("normalizePath", &[destination])?;
    if same(&from, &to) {
        let resolution_strategy = config.call(
            "get",
            &[
                &Value::from("copy_destination_same_as_source"),
                &Value::from("try"),
            ],
        )?;
        if same(&resolution_strategy, &Value::from("fail")) {
            return Err(php::to_thrown(&call_static(
                r"League\Flysystem\UnableToCopyFile",
                "sourceAndDestinationAreTheSame",
                &[source, destination],
            )?));
        } else if same(&resolution_strategy, &Value::from("ignore")) {
            return Ok(Value::Null);
        }
    }
    this.get("adapter")?.call("copy", &[&from, &to, &config])?;
    Ok(Value::Null)
}

/// `lastModified()`.
fn last_modified(this: &Value, args: &[Value]) -> Outcome {
    let path = &args[0];
    this.get("adapter")?
        .call(
            "lastModified",
            &[&this.get("pathNormalizer")?.call("normalizePath", &[path])?],
        )?
        .call("lastModified", &[])
}

/// `fileSize()`.
fn file_size(this: &Value, args: &[Value]) -> Outcome {
    let path = &args[0];
    this.get("adapter")?
        .call(
            "fileSize",
            &[&this.get("pathNormalizer")?.call("normalizePath", &[path])?],
        )?
        .call("fileSize", &[])
}

/// `setVisibility()`.
fn set_visibility(this: &Value, args: &[Value]) -> Outcome {
    let path = &args[0];
    let visibility = &args[1];
    this.get("adapter")?.call(
        "setVisibility",
        &[
            &this.get("pathNormalizer")?.call("normalizePath", &[path])?,
            visibility,
        ],
    )?;
    Ok(Value::Null)
}

/// `visibility()`.
fn visibility(this: &Value, args: &[Value]) -> Outcome {
    let path = &args[0];
    this.get("adapter")?
        .call(
            "visibility",
            &[&this.get("pathNormalizer")?.call("normalizePath", &[path])?],
        )?
        .call("visibility", &[])
}

/// `resolveConfigForMoveAndCopy()`.
fn resolve_config_for_move_and_copy(this: &Value, args: &[Value]) -> Outcome {
    let config = &args[0];
    let retain_visibility = this.get("config")?.call(
        "get",
        &[
            &Value::from("retain_visibility"),
            &match config.item(&Value::from("retain_visibility"))? {
                Value::Null => Value::from(true),
                value => value,
            },
        ],
    )?;
    let mut full_config = this.get("config")?.call("extend", &[config])?;
    if retain_visibility.is_truthy()
        && !php::array_key_exists(&[&Value::from("visibility"), config])?.is_truthy()
    {
        full_config = full_config
            .call("withoutSettings", &[&Value::from("visibility")])?
            .call("extend", &[config])?;
    }
    Ok(full_config)
}
