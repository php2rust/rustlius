//! `RecursiveFileLocator`.
//!
//! Upstream: sylius/theme-bundle/src/Locator/RecursiveFileLocator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ThemeBundle\Locator\RecursiveFileLocator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ThemeBundle\Locator\FileLocatorInterface"])
        .import(&[
            "Generator",
            r"Sylius\Bundle\ThemeBundle\Factory\FinderFactoryInterface",
        ])
        .property("private FinderFactoryInterface $finderFactory")
        .property("private array $paths")
        .property("private ?int $depth")
        .method(
            "__construct(FinderFactoryInterface $finderFactory, array $paths, ?int $depth = null)",
            constructor,
        )
        .method("locateFileNamed(string $name): string", locate_file_named)
        .method("locateFilesNamed(string $name): array", locate_files_named)
        .method(
            "private doLocateFilesNamed(string $name): Generator",
            do_locate_files_named,
        )
        .method(
            "private assertNameIsNotEmpty(string $name): void",
            assert_name_is_not_empty,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let finder_factory = &args[0];
    let paths = &args[1];
    let depth = &args[2];
    this.set("finderFactory", finder_factory.clone())?;
    this.set("paths", paths.clone())?;
    this.set("depth", depth.clone())?;
    Ok(Value::Null)
}

/// `locateFileNamed()`.
fn locate_file_named(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    this.call("doLocateFilesNamed", &[name])?.item(&0.into())
}

/// `locateFilesNamed()`.
fn locate_files_named(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    this.call("doLocateFilesNamed", &[name])
}

/// `doLocateFilesNamed()`: a list in the place of a generator.
fn do_locate_files_named(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    this.call("assertNameIsNotEmpty", &[name])?;
    let mut found = Vec::new();
    for (_, path) in this.get("paths")?.pairs()? {
        match php::attempt(|| {
            let finder = this.get("finderFactory")?.call("create", &[])?;
            if !this.get("depth")?.is_null() {
                finder.call(
                    "depth",
                    &[&php::sprintf(&[
                        &Value::from("<= %d"),
                        &this.get("depth")?,
                    ])?],
                )?;
            }
            finder
                .call("files", &[])?
                .call("followLinks", &[])?
                .call("name", &[name])?
                .call("ignoreUnreadableDirs", &[])?
                .call("in", &[&path])?;
            for (_, file) in finder.pairs()? {
                found.push(file.call("getPathname", &[])?);
            }
            Ok(())
        }) {
            Ok(()) => {}
            Err(thrown) if php::is_thrown(&thrown, &["InvalidArgumentException"]) => {}
            Err(thrown) => return Err(thrown),
        }
    }
    if found.is_empty() {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from(
                    "The file \"%s\" does not exist (searched in the following directories: %s).",
                ),
                name,
                &php::implode(&[&Value::from(", "), &this.get("paths")?])?,
            ])?],
        )?);
    }
    Ok(PhpArray::list(found).into())
}

/// `assertNameIsNotEmpty()`.
fn assert_name_is_not_empty(_: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    if same(&Value::from(""), name) {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&Value::from(
                "An empty file name is not valid to be located.",
            )],
        )?);
    }
    Ok(Value::Null)
}
