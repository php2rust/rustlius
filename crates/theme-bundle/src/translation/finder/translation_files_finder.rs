//! `TranslationFilesFinder`.
//!
//! Upstream: sylius/theme-bundle/src/Translation/Finder/TranslationFilesFinder.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ThemeBundle\Translation\Finder\TranslationFilesFinder";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\ThemeBundle\Translation\Finder\TranslationFilesFinderInterface",
        ])
        .import(&[r"Sylius\Bundle\ThemeBundle\Factory\FinderFactoryInterface"])
        .property("private FinderFactoryInterface $finderFactory")
        .setter(
            "__construct(FinderFactoryInterface $finderFactory)",
            "finderFactory",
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
    match php::attempt(|| {
        let finder = this.get("finderFactory")?.call("create", &[])?;
        finder.call("ignoreUnreadableDirs", &[])?.call(
            "in",
            &[&php::concat(&[path, &Value::from("/translations")])?],
        )?;
        Ok(finder)
    }) {
        Ok(value) => return Ok(value),
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[r"Symfony\Component\Finder\Exception\DirectoryNotFoundException"],
            ) =>
        {
            return Ok(Value::from(PhpArray::new()));
        }
        Err(thrown) => return Err(thrown),
    }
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
