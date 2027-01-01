//! `Filesystem`.
//!
//! Upstream: sylius/theme-bundle/src/Filesystem/Filesystem.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ThemeBundle\Filesystem\Filesystem";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ThemeBundle\Filesystem\FilesystemInterface"])
        .import(&["Traversable"])
        .property(r"private \Symfony\Component\Filesystem\Filesystem $filesystem")
        .method("__construct()", constructor)
        .method("getFileContents(string $file): string", get_file_contents)
        .method(
            "copy(string $originFile, string $targetFile, bool $override = false)",
            copy,
        )
        .method("mkdir($dirs, int $mode = 511)", mkdir)
        .method("exists($files)", exists)
        .method(
            "touch($files, ?int $time = null, ?int $atime = null)",
            touch,
        )
        .method("remove($files)", remove)
        .method(
            "chmod($files, int $mode, int $umask = 0, bool $recursive = false)",
            chmod,
        )
        .method(
            "chown($files, string $user, bool $recursive = false)",
            chown,
        )
        .method(
            "chgrp($files, string $group, bool $recursive = false)",
            chgrp,
        )
        .method(
            "rename(string $origin, string $target, bool $overwrite = false)",
            rename,
        )
        .method(
            "symlink(string $originDir, string $targetDir, bool $copyOnWindows = false)",
            symlink,
        )
        .method(
            "mirror(\
                 string $originDir, string $targetDir, ?Traversable $iterator = null, array \
                 $options = [])",
            mirror,
        )
        .method(
            "makePathRelative(string $endPath, string $startPath)",
            make_path_relative,
        )
        .method("isAbsolutePath(string $file)", is_absolute_path)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.set(
        "filesystem",
        construct(r"Symfony\Component\Filesystem\Filesystem", &[])?,
    )?;
    Ok(Value::Null)
}

/// `getFileContents()`.
fn get_file_contents(_: &Value, args: &[Value]) -> Outcome {
    let file = &args[0];
    php::strval(&php::file_get_contents(&[file])?)
}

/// `copy()`.
fn copy(this: &Value, args: &[Value]) -> Outcome {
    let origin_file = &args[0];
    let target_file = &args[1];
    let override_ = &args[2];
    this.get("filesystem")?
        .call("copy", &[origin_file, target_file, override_])?;
    Ok(Value::Null)
}

/// `mkdir()`.
fn mkdir(this: &Value, args: &[Value]) -> Outcome {
    let dirs = &args[0];
    let mode = &args[1];
    this.get("filesystem")?.call("mkdir", &[dirs, mode])?;
    Ok(Value::Null)
}

/// `exists()`.
fn exists(this: &Value, args: &[Value]) -> Outcome {
    let files = &args[0];
    this.get("filesystem")?.call("exists", &[files])
}

/// `touch()`.
fn touch(this: &Value, args: &[Value]) -> Outcome {
    let files = &args[0];
    let time = &args[1];
    let atime = &args[2];
    this.get("filesystem")?
        .call("touch", &[files, time, atime])?;
    Ok(Value::Null)
}

/// `remove()`.
fn remove(this: &Value, args: &[Value]) -> Outcome {
    let files = &args[0];
    this.get("filesystem")?.call("remove", &[files])?;
    Ok(Value::Null)
}

/// `chmod()`.
fn chmod(this: &Value, args: &[Value]) -> Outcome {
    let files = &args[0];
    let mode = &args[1];
    let umask = &args[2];
    let recursive = &args[3];
    this.get("filesystem")?
        .call("chmod", &[files, mode, umask, recursive])?;
    Ok(Value::Null)
}

/// `chown()`.
fn chown(this: &Value, args: &[Value]) -> Outcome {
    let files = &args[0];
    let user = &args[1];
    let recursive = &args[2];
    this.get("filesystem")?
        .call("chown", &[files, user, recursive])?;
    Ok(Value::Null)
}

/// `chgrp()`.
fn chgrp(this: &Value, args: &[Value]) -> Outcome {
    let files = &args[0];
    let group = &args[1];
    let recursive = &args[2];
    this.get("filesystem")?
        .call("chgrp", &[files, group, recursive])?;
    Ok(Value::Null)
}

/// `rename()`.
fn rename(this: &Value, args: &[Value]) -> Outcome {
    let origin = &args[0];
    let target = &args[1];
    let overwrite = &args[2];
    this.get("filesystem")?
        .call("rename", &[origin, target, overwrite])?;
    Ok(Value::Null)
}

/// `symlink()`.
fn symlink(this: &Value, args: &[Value]) -> Outcome {
    let origin_dir = &args[0];
    let target_dir = &args[1];
    let copy_on_windows = &args[2];
    this.get("filesystem")?
        .call("symlink", &[origin_dir, target_dir, copy_on_windows])?;
    Ok(Value::Null)
}

/// `mirror()`.
fn mirror(this: &Value, args: &[Value]) -> Outcome {
    let origin_dir = &args[0];
    let target_dir = &args[1];
    let iterator = &args[2];
    let options = &args[3];
    this.get("filesystem")?
        .call("mirror", &[origin_dir, target_dir, iterator, options])?;
    Ok(Value::Null)
}

/// `makePathRelative()`.
fn make_path_relative(this: &Value, args: &[Value]) -> Outcome {
    let end_path = &args[0];
    let start_path = &args[1];
    this.get("filesystem")?
        .call("makePathRelative", &[end_path, start_path])
}

/// `isAbsolutePath()`.
fn is_absolute_path(this: &Value, args: &[Value]) -> Outcome {
    let file = &args[0];
    this.get("filesystem")?.call("isAbsolutePath", &[file])
}
