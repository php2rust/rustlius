//! `OrderingTranslationFilesFinder`.
//!
//! Upstream: sylius/theme-bundle/src/Translation/Finder/OrderingTranslationFilesFinder.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ThemeBundle\Translation\Finder\OrderingTranslationFilesFinder";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\ThemeBundle\Translation\Finder\TranslationFilesFinderInterface",
        ])
        .property("private TranslationFilesFinderInterface $translationFilesFinder")
        .setter(
            "__construct(TranslationFilesFinderInterface $translationFilesFinder)",
            "translationFilesFinder",
        )
        .method(
            "findTranslationFiles(string $path): array",
            find_translation_files,
        )
        .register();
}

/// `findTranslationFiles()`.
fn find_translation_files(this: &Value, args: &[Value]) -> Outcome {
    let path = &args[0];
    let mut files = this
        .get("translationFilesFinder")?
        .call("findTranslationFiles", &[path])?;
    php::usort(
        &mut files,
        &[&{
            let path = path.clone();
            php::closure(move |args| {
                let mut first_file = args[0].clone();
                let mut second_file = args[1].clone();
                first_file = php::str_replace(&[&path, &Value::from(""), &first_file])?;
                second_file = php::str_replace(&[&path, &Value::from(""), &second_file])?;
                Ok(Value::from(ops::spaceship(
                    &php::intval(&php::strpos(&[&first_file, &Value::from("translations")])?),
                    &php::intval(&php::strpos(&[&second_file, &Value::from("translations")])?),
                )))
            })
        }],
    )?;
    Ok(files)
}
