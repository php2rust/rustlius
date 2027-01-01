//! Files in a directory of this computer.
//!
//! The text of a system error is that of Rust, where PHP gives the text
//! of its last warning. Writing does not lock the file.
//!
//! Upstream: league/flysystem-local LocalFilesystemAdapter.php

use std::path::Path;
use std::time::UNIX_EPOCH;
use std::{fs, io};

use php_class::prelude::*;
use php2rs_compatibility_tools::value::PhpString;

/// The name of the class.
pub const CLASS: &str = r"League\Flysystem\Local\LocalFilesystemAdapter";

const FILE: &str = r"League\Flysystem\FileAttributes";
const DIRECTORY: &str = r"League\Flysystem\DirectoryAttributes";
/// The flag that leaves links out of a list.
const SKIP_LINKS: i64 = 1;

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"League\Flysystem\FilesystemAdapter",
            r"League\Flysystem\ChecksumProvider",
        ])
        .import(&[
            r"League\Flysystem\Config",
            r"League\Flysystem\PathPrefixer",
            r"League\Flysystem\UnixVisibility\VisibilityConverter",
            r"League\MimeTypeDetection\MimeTypeDetector",
        ])
        .property("private PathPrefixer $prefixer")
        .property("private VisibilityConverter $visibility")
        .property("private string $rootLocation")
        .property("private $rootLocationIsSetup = false")
        .property("private int $linkHandling")
        .method(
            "__construct(string $location, ?VisibilityConverter $visibility = null, \
             int $writeFlags = 2, int $linkHandling = 2, \
             ?MimeTypeDetector $mimeTypeDetector = null, bool $lazyRootCreation = false, \
             bool $useInconclusiveMimeTypeFallback = false)",
            constructor,
        )
        .method(
            "write(string $path, string $contents, Config $config): void",
            write,
        )
        .method("read(string $path): string", read)
        .method("delete(string $path): void", delete)
        .method("deleteDirectory(string $prefix): void", delete_directory)
        .method(
            "createDirectory(string $path, Config $config): void",
            create_directory,
        )
        .method(
            "listContents(string $path, bool $deep): iterable",
            list_contents,
        )
        .method(
            "move(string $source, string $destination, Config $config): void",
            move_file,
        )
        .method(
            "copy(string $source, string $destination, Config $config): void",
            copy_file,
        )
        .method("fileExists(string $location): bool", |this, args| {
            Ok(Path::new(&full_path(this, &args[0])?).is_file().into())
        })
        .method("directoryExists(string $location): bool", |this, args| {
            Ok(Path::new(&full_path(this, &args[0])?).is_dir().into())
        })
        .method(
            "setVisibility(string $path, string $visibility): void",
            |this, args| set_visibility(this, &args[0], &args[1]),
        )
        .method("visibility(string $path): FileAttributes", visibility)
        .method("lastModified(string $path): FileAttributes", last_modified)
        .method("fileSize(string $path): FileAttributes", file_size)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let separator = Value::from("/");
    this.set(
        "prefixer",
        construct(r"League\Flysystem\PathPrefixer", &[&args[0], &separator])?,
    )?;
    let visibility = if args[1].is_null() {
        construct(
            r"League\Flysystem\UnixVisibility\PortableVisibilityConverter",
            &[],
        )?
    } else {
        args[1].clone()
    };
    this.set("visibility", visibility)?;
    this.set("rootLocation", args[0].clone())?;
    this.set("linkHandling", args[3].clone())?;
    if !args[5].is_truthy() {
        ensure_root(this)?;
    }
    Ok(Value::Null)
}

fn full_path(this: &Value, path: &Value) -> Outcome<String> {
    text(&this.get("prefixer")?.call("prefixPath", &[path])?)
}

fn text(value: &Value) -> Outcome<String> {
    Ok(ops::to_string(value)?.to_string())
}

fn ensure_root(this: &Value) -> Outcome<()> {
    if this.get("rootLocationIsSetup")?.is_truthy() {
        return Ok(());
    }
    let mode = directory_mode(this, &Value::Null)?;
    ensure_directory(&text(&this.get("rootLocation")?)?, mode)?;
    this.set("rootLocationIsSetup", true)?;
    Ok(())
}

/// The permissions of a new directory with this visibility.
fn directory_mode(this: &Value, visibility: &Value) -> Outcome<u32> {
    let converter = this.get("visibility")?;
    let mode = if visibility.is_null() {
        converter.call("defaultForDirectories", &[])?
    } else {
        converter.call("forDirectory", &[visibility])?
    };
    Ok(u32::try_from(ops::to_int(&mode)).unwrap_or_default())
}

fn ensure_directory(path: &str, mode: u32) -> Outcome<()> {
    if Path::new(path).is_dir() {
        return Ok(());
    }
    match make_directories(path, mode) {
        Err(error) if !Path::new(path).is_dir() => Err(failure(
            r"League\Flysystem\UnableToCreateDirectory",
            "atLocation",
            &[&path.into(), &reason(&error)],
        )?),
        _ => Ok(()),
    }
}

/// `mkdir()` with all parents.
fn make_directories(path: &str, mode: u32) -> io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, mode);
    #[cfg(not(unix))]
    let _ = mode;
    builder.create(path)
}

/// Makes the directory of a file that is written next.
fn ensure_parent(this: &Value, file: &str, config: &Value) -> Outcome<()> {
    ensure_root(this)?;
    let visibility = config.call("get", &[&"directory_visibility".into()])?;
    let parent = Path::new(file)
        .parent()
        .map_or_else(|| ".".into(), |parent| parent.to_string_lossy());
    ensure_directory(&parent, directory_mode(this, &visibility)?)
}

/// The exception of a static constructor.
fn failure(class: &str, method: &str, arguments: &[&Value]) -> Outcome<Thrown> {
    Ok(php::to_thrown(&call_static(class, method, arguments)?))
}

fn reason(error: &io::Error) -> Value {
    error.to_string().into()
}

/// `write()`.
fn write(this: &Value, args: &[Value]) -> Outcome {
    let [path, contents, config] = args else {
        return Ok(Value::Null);
    };
    let location = full_path(this, path)?;
    ensure_parent(this, &location, config)?;
    fs::write(&location, ops::to_string(contents)?.as_bytes()).or_else(|error| {
        Err(failure(
            r"League\Flysystem\UnableToWriteFile",
            "atLocation",
            &[path, &reason(&error)],
        )?)
    })?;
    apply_visibility(this, path, &config.call("get", &[&"visibility".into()])?)
}

fn apply_visibility(this: &Value, path: &Value, visibility: &Value) -> Outcome {
    if visibility.is_truthy() {
        set_visibility(this, path, visibility)?;
    }
    Ok(Value::Null)
}

/// `read()`.
fn read(this: &Value, args: &[Value]) -> Outcome {
    match fs::read(full_path(this, &args[0])?) {
        Ok(contents) => Ok(PhpString::from(contents).into()),
        Err(error) => Err(failure(
            r"League\Flysystem\UnableToReadFile",
            "fromLocation",
            &[&args[0], &reason(&error)],
        )?),
    }
}

/// `delete()`.
fn delete(this: &Value, args: &[Value]) -> Outcome {
    let location = full_path(this, &args[0])?;
    match fs::remove_file(&location) {
        Err(error) if Path::new(&location).exists() => Err(failure(
            r"League\Flysystem\UnableToDeleteFile",
            "atLocation",
            &[&location.into(), &reason(&error)],
        )?),
        _ => Ok(Value::Null),
    }
}

/// `deleteDirectory()`. A link in the directory is deleted, not its target.
fn delete_directory(this: &Value, args: &[Value]) -> Outcome {
    let location = full_path(this, &args[0])?;
    if !Path::new(&location).is_dir() {
        return Ok(Value::Null);
    }
    match fs::remove_dir_all(&location) {
        Ok(()) => Ok(Value::Null),
        Err(error) => Err(failure(
            r"League\Flysystem\UnableToDeleteDirectory",
            "atLocation",
            &[&args[0], &reason(&error)],
        )?),
    }
}

/// `createDirectory()`.
fn create_directory(this: &Value, args: &[Value]) -> Outcome {
    ensure_root(this)?;
    let location = full_path(this, &args[0])?;
    let of_directory = args[1].call("get", &[&"directory_visibility".into()])?;
    let visibility = args[1].call("get", &[&"visibility".into(), &of_directory])?;
    let mode = directory_mode(this, &visibility)?;
    if Path::new(&location).is_dir() {
        set_permissions(this, &location, mode)?;
        return Ok(Value::Null);
    }
    match make_directories(&location, mode) {
        Ok(()) => Ok(Value::Null),
        Err(error) => Err(failure(
            r"League\Flysystem\UnableToCreateDirectory",
            "atLocation",
            &[&args[0], &reason(&error)],
        )?),
    }
}

/// `listContents()`. A directory comes before what it contains.
fn list_contents(this: &Value, args: &[Value]) -> Outcome {
    let location = full_path(this, &args[0])?;
    let mut found = PhpArray::new();
    if Path::new(&location).is_dir() {
        list(this, &location, args[1].is_truthy(), &mut found)?;
    }
    Ok(found.into())
}

fn list(this: &Value, directory: &str, deep: bool, found: &mut PhpArray) -> Outcome<()> {
    let entries = fs::read_dir(directory).or_else(|error| {
        Err(php::exception(
            "UnexpectedValueException",
            &[&reason(&error)],
        )?)
    })?;
    for entry in entries.flatten() {
        let location = Path::new(directory).join(entry.file_name());
        let location = location.to_string_lossy();
        // A file that another program deleted is not in the list.
        let Ok(metadata) = fs::symlink_metadata(&*location) else {
            continue;
        };
        if metadata.is_symlink() {
            if ops::to_int(&this.get("linkHandling")?) & SKIP_LINKS != 0 {
                continue;
            }
            return Err(failure(
                r"League\Flysystem\SymbolicLinkEncountered",
                "atLocation",
                &[&(*location).into()],
            )?);
        }
        found.push(attributes(this, &location, &metadata)?).ok();
        if deep && metadata.is_dir() {
            list(this, &location, deep, found)?;
        }
    }
    Ok(())
}

/// What the list says about one file or directory.
fn attributes(this: &Value, location: &str, metadata: &fs::Metadata) -> Outcome {
    let path = this
        .get("prefixer")?
        .call("stripPrefix", &[&location.into()])?;
    let converter = this.get("visibility")?;
    let mode = Value::from(permissions(metadata));
    let changed = modified(metadata);
    if metadata.is_dir() {
        let visibility = converter.call("inverseForDirectory", &[&mode])?;
        return construct(DIRECTORY, &[&path, &visibility, &changed]);
    }
    let visibility = converter.call("inverseForFile", &[&mode])?;
    construct(FILE, &[&path, &size(metadata), &visibility, &changed])
}

#[cfg(unix)]
fn permissions(metadata: &fs::Metadata) -> i64 {
    i64::from(std::os::unix::fs::MetadataExt::mode(metadata) & 0o777)
}

/// Without permissions of Unix, PHP gives these.
#[cfg(not(unix))]
fn permissions(metadata: &fs::Metadata) -> i64 {
    match (metadata.is_dir(), metadata.permissions().readonly()) {
        (true, _) => 0o777,
        (false, true) => 0o444,
        (false, false) => 0o666,
    }
}

fn modified(metadata: &fs::Metadata) -> Value {
    metadata
        .modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .and_then(|since| i64::try_from(since.as_secs()).ok())
        .map_or(Value::Null, Value::from)
}

fn size(metadata: &fs::Metadata) -> Value {
    i64::try_from(metadata.len()).unwrap_or(i64::MAX).into()
}

/// `move()`.
fn move_file(this: &Value, args: &[Value]) -> Outcome {
    let [source, destination, config] = args else {
        return Ok(Value::Null);
    };
    let to = full_path(this, destination)?;
    ensure_parent(this, &to, config)?;
    fs::rename(full_path(this, source)?, &to).or_else(|error| {
        Err(failure(
            r"League\Flysystem\UnableToMoveFile",
            "because",
            &[&reason(&error), source, destination],
        )?)
    })?;
    let visibility = config.call("get", &[&"visibility".into()])?;
    apply_visibility(this, destination, &visibility)
}

/// `copy()`.
fn copy_file(this: &Value, args: &[Value]) -> Outcome {
    let [source, destination, config] = args else {
        return Ok(Value::Null);
    };
    let (from, to) = (full_path(this, source)?, full_path(this, destination)?);
    ensure_parent(this, &to, config)?;
    if from != to {
        fs::copy(&from, &to).or_else(|error| {
            Err(failure(
                r"League\Flysystem\UnableToCopyFile",
                "because",
                &[&reason(&error), source, destination],
            )?)
        })?;
    }
    let retain = config.call("get", &[&"retain_visibility".into(), &true.into()])?;
    let of_source = if retain.is_truthy() {
        this.call("visibility", &[source])?
            .call("visibility", &[])?
    } else {
        Value::Null
    };
    let visibility = config.call("get", &[&"visibility".into(), &of_source])?;
    apply_visibility(this, destination, &visibility)
}

/// `setVisibility()`.
fn set_visibility(this: &Value, path: &Value, visibility: &Value) -> Outcome {
    let location = full_path(this, path)?;
    let method = if Path::new(&location).is_dir() {
        "forDirectory"
    } else {
        "forFile"
    };
    let mode = this.get("visibility")?.call(method, &[visibility])?;
    let mode = u32::try_from(ops::to_int(&mode)).unwrap_or_default();
    set_permissions(this, &location, mode)?;
    Ok(Value::Null)
}

fn set_permissions(this: &Value, location: &str, mode: u32) -> Outcome<()> {
    #[cfg(unix)]
    if let Err(error) =
        fs::set_permissions(location, std::os::unix::fs::PermissionsExt::from_mode(mode))
    {
        let path = this
            .get("prefixer")?
            .call("stripPrefix", &[&location.into()])?;
        return Err(failure(
            r"League\Flysystem\UnableToSetVisibility",
            "atLocation",
            &[&path, &reason(&error)],
        )?);
    }
    #[cfg(not(unix))]
    let _ = (this, location, mode);
    Ok(())
}

/// The data of a file, or the exception of `method`.
fn metadata(this: &Value, path: &Value, method: &str) -> Outcome<fs::Metadata> {
    fs::metadata(full_path(this, path)?).or_else(|error| {
        Err(failure(
            r"League\Flysystem\UnableToRetrieveMetadata",
            method,
            &[path, &reason(&error)],
        )?)
    })
}

/// `visibility()`.
fn visibility(this: &Value, args: &[Value]) -> Outcome {
    let mode = permissions(&metadata(this, &args[0], "visibility")?);
    let visibility = this
        .get("visibility")?
        .call("inverseForFile", &[&mode.into()])?;
    construct(FILE, &[&args[0], &Value::Null, &visibility])
}

/// `lastModified()`.
fn last_modified(this: &Value, args: &[Value]) -> Outcome {
    let changed = modified(&metadata(this, &args[0], "lastModified")?);
    construct(FILE, &[&args[0], &Value::Null, &Value::Null, &changed])
}

/// `fileSize()`.
fn file_size(this: &Value, args: &[Value]) -> Outcome {
    let found = metadata(this, &args[0], "fileSize")?;
    if found.is_dir() {
        return Err(failure(
            r"League\Flysystem\UnableToRetrieveMetadata",
            "fileSize",
            &[&args[0], &"".into()],
        )?);
    }
    construct(FILE, &[&args[0], &size(&found)])
}
