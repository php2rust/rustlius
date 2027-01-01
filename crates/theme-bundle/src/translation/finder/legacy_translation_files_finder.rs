//! `LegacyTranslationFilesFinder`.
//!
//! Upstream: sylius/theme-bundle/src/Translation/Finder/LegacyTranslationFilesFinder.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ThemeBundle\Translation\Finder\LegacyTranslationFilesFinder";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\ThemeBundle\Translation\Finder\TranslationFilesFinderInterface",
        ])
        .import(&[r"Sylius\Bundle\ThemeBundle\Factory\FinderFactoryInterface"])
        .property("private FinderFactoryInterface $finderFactory")
        .method(
            "__construct(FinderFactoryInterface $finderFactory)",
            constructor,
        )
        .method(
            "findTranslationFiles(string $path): array",
            find_translation_files,
        )
        .method("private getFiles(string $path): iterable", get_files)
        .method(
            "private isTranslationFile(string $file): bool",
            is_translation_file,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let finder_factory = &args[0];
    php::trigger_error(&[
        &php::sprintf(&[
            &Value::from(
                "\"%s\" is deprecated since Sylius/ThemeBundle 2.0 and will be removed in \
                 3.0.",
            ),
            &Value::from(
                r"Sylius\Bundle\ThemeBundle\Translation\Finder\LegacyTranslationFilesFinder",
            ),
        ])?,
        &Value::from(16384),
    ])?;
    this.set("finderFactory", finder_factory.clone())?;
    Ok(Value::Null)
}

/// `findTranslationFiles()`.
fn find_translation_files(this: &Value, args: &[Value]) -> Outcome {
    let path = &args[0];
    let theme_files = this.call("getFiles", &[path])?;
    let mut translations_files = Value::from(PhpArray::new());
    for (_, theme_file) in theme_files.pairs()? {
        let theme_filepath = php::strval(&theme_file)?;
        if !this
            .call("isTranslationFile", &[&theme_filepath])?
            .is_truthy()
        {
            continue;
        }
        php::assign(&mut translations_files, &[None], theme_filepath.clone())?;
    }
    Ok(translations_files)
}

/// `getFiles()`.
fn get_files(this: &Value, args: &[Value]) -> Outcome {
    let path = &args[0];
    let finder = this.get("finderFactory")?.call("create", &[])?;
    finder
        .call("ignoreUnreadableDirs", &[])?
        .call("in", &[path])?;
    Ok(finder)
}

/// `isTranslationFile()`.
fn is_translation_file(_: &Value, args: &[Value]) -> Outcome {
    let file = &args[0];
    Ok(Value::from(
        !same(
            &Value::from(false),
            &php::strpos(&[
                file,
                &php::concat(&[&Value::from("translations"), &Value::from("/")])?,
            ])?,
        ) && php::preg_match(&[
            &Value::from(r"/^[^\.]+?\.[a-zA-Z_]{2,}?\.[a-z0-9]{2,}?$/"),
            &php::basename(&[file])?,
        ])?
        .is_truthy(),
    ))
}
