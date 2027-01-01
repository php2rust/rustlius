//! `ThemeLoader`.
//!
//! Upstream: sylius/theme-bundle/src/Loader/ThemeLoader.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ThemeBundle\Loader\ThemeLoader";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ThemeBundle\Loader\ThemeLoaderInterface"])
        .import(&[
            r"Sylius\Bundle\ThemeBundle\Configuration\ConfigurationProviderInterface",
            r"Sylius\Bundle\ThemeBundle\Factory\ThemeAuthorFactoryInterface",
            r"Sylius\Bundle\ThemeBundle\Factory\ThemeFactoryInterface",
            r"Sylius\Bundle\ThemeBundle\Factory\ThemeScreenshotFactoryInterface",
        ])
        .property("private ConfigurationProviderInterface $configurationProvider")
        .property("private ThemeFactoryInterface $themeFactory")
        .property("private ThemeAuthorFactoryInterface $themeAuthorFactory")
        .property("private ThemeScreenshotFactoryInterface $themeScreenshotFactory")
        .property("private CircularDependencyCheckerInterface $circularDependencyChecker")
        .method(
            "__construct(\
                 ConfigurationProviderInterface $configurationProvider, ThemeFactoryInterface \
                 $themeFactory, ThemeAuthorFactoryInterface $themeAuthorFactory, \
                 ThemeScreenshotFactoryInterface $themeScreenshotFactory, \
                 CircularDependencyCheckerInterface $circularDependencyChecker)",
            constructor,
        )
        .method("load(): array", load)
        .method(
            "private hydrateThemes(array $configurations): array",
            hydrate_themes,
        )
        .method(
            "private checkForCircularDependencies(array $themes): void",
            check_for_circular_dependencies,
        )
        .method(
            "private convertParentsNamesToParentsObjects(\
                 string $themeName, array $parentsNames, array $existingThemes): array",
            convert_parents_names_to_parents_objects,
        )
        .method(
            "private convertAuthorsArraysToAuthorsObjects(array $authorsArrays): array",
            convert_authors_arrays_to_authors_objects,
        )
        .method(
            "private convertScreenshotsArraysToScreenshotsObjects(\
                 array $screenshotsArrays): array",
            convert_screenshots_arrays_to_screenshots_objects,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let configuration_provider = &args[0];
    let theme_factory = &args[1];
    let theme_author_factory = &args[2];
    let theme_screenshot_factory = &args[3];
    let circular_dependency_checker = &args[4];
    this.set("configurationProvider", configuration_provider.clone())?;
    this.set("themeFactory", theme_factory.clone())?;
    this.set("themeAuthorFactory", theme_author_factory.clone())?;
    this.set("themeScreenshotFactory", theme_screenshot_factory.clone())?;
    this.set(
        "circularDependencyChecker",
        circular_dependency_checker.clone(),
    )?;
    Ok(Value::Null)
}

/// `load()`.
fn load(this: &Value, _: &[Value]) -> Outcome {
    let configurations = this
        .get("configurationProvider")?
        .call("getConfigurations", &[])?;
    let themes = this.call("hydrateThemes", &[&configurations])?;
    this.call("checkForCircularDependencies", &[&themes])?;
    php::array_values(&[&themes])
}

/// `hydrateThemes()`.
fn hydrate_themes(this: &Value, args: &[Value]) -> Outcome {
    let configurations = &args[0];
    let mut themes = Value::from(PhpArray::new());
    for (_, configuration) in configurations.pairs()? {
        php::assign(
            &mut themes,
            &[Some(configuration.item(&Value::from("name"))?)],
            this.get("themeFactory")?.call(
                "create",
                &[
                    &configuration.item(&Value::from("name"))?,
                    &configuration.item(&Value::from("path"))?,
                ],
            )?,
        )?;
    }
    for (_, configuration) in configurations.pairs()? {
        let theme = themes.item(&configuration.item(&Value::from("name"))?)?;
        theme.call(
            "setTitle",
            &[&match configuration.item(&Value::from("title"))? {
                Value::Null => Value::Null,
                value => value,
            }],
        )?;
        theme.call(
            "setDescription",
            &[&match configuration.item(&Value::from("description"))? {
                Value::Null => Value::Null,
                value => value,
            }],
        )?;
        let parent_themes = this.call(
            "convertParentsNamesToParentsObjects",
            &[
                &configuration.item(&Value::from("name"))?,
                &configuration.item(&Value::from("parents"))?,
                &themes,
            ],
        )?;
        for (_, parent_theme) in parent_themes.pairs()? {
            theme.call("addParent", &[&parent_theme])?;
        }
        let theme_authors = this.call(
            "convertAuthorsArraysToAuthorsObjects",
            &[&configuration.item(&Value::from("authors"))?],
        )?;
        for (_, theme_author) in theme_authors.pairs()? {
            theme.call("addAuthor", &[&theme_author])?;
        }
        let theme_screenshots = this.call(
            "convertScreenshotsArraysToScreenshotsObjects",
            &[&configuration.item(&Value::from("screenshots"))?],
        )?;
        for (_, theme_screenshot) in theme_screenshots.pairs()? {
            theme.call("addScreenshot", &[&theme_screenshot])?;
        }
    }
    Ok(themes)
}

/// `checkForCircularDependencies()`.
fn check_for_circular_dependencies(this: &Value, args: &[Value]) -> Outcome {
    let themes = &args[0];
    match php::attempt(|| {
        for (_, theme) in themes.pairs()? {
            this.get("circularDependencyChecker")?
                .call("check", &[&theme])?;
        }
        Ok(())
    }) {
        Ok(()) => {}
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[r"Sylius\Bundle\ThemeBundle\Loader\CircularDependencyFoundException"],
            ) =>
        {
            let exception = php::caught(thrown);
            return Err(php::exception(
                r"Sylius\Bundle\ThemeBundle\Loader\ThemeLoadingFailedException",
                &[
                    &Value::from("Circular dependency found."),
                    &Value::from(0),
                    &exception,
                ],
            )?);
        }
        Err(thrown) => return Err(thrown),
    }
    Ok(Value::Null)
}

/// `convertParentsNamesToParentsObjects()`.
fn convert_parents_names_to_parents_objects(_: &Value, args: &[Value]) -> Outcome {
    let theme_name = &args[0];
    let parents_names = &args[1];
    let existing_themes = &args[2];
    php::array_map(&[
        &{
            let theme_name = theme_name.clone();
            let existing_themes = existing_themes.clone();
            php::closure(move |args| {
                let parent_name = &args[0];
                if !existing_themes.has_item(parent_name)? {
                    return Err(php::exception(
                        r"Sylius\Bundle\ThemeBundle\Loader\ThemeLoadingFailedException",
                        &[&php::sprintf(&[
                            &Value::from("Unexisting theme \"%s\" is required by \"%s\"."),
                            parent_name,
                            &theme_name,
                        ])?],
                    )?);
                }
                existing_themes.item(parent_name)
            })
        },
        parents_names,
    ])
}

/// `convertAuthorsArraysToAuthorsObjects()`.
fn convert_authors_arrays_to_authors_objects(this: &Value, args: &[Value]) -> Outcome {
    let authors_arrays = &args[0];
    php::array_map(&[
        &{
            let this = this.clone();
            php::closure(move |args| {
                let this = &this;
                let author_array = &args[0];
                this.get("themeAuthorFactory")?
                    .call("createFromArray", &[author_array])
            })
        },
        authors_arrays,
    ])
}

/// `convertScreenshotsArraysToScreenshotsObjects()`.
fn convert_screenshots_arrays_to_screenshots_objects(this: &Value, args: &[Value]) -> Outcome {
    let screenshots_arrays = &args[0];
    php::array_map(&[
        &{
            let this = this.clone();
            php::closure(move |args| {
                let this = &this;
                let screenshot_array = &args[0];
                this.get("themeScreenshotFactory")?
                    .call("createFromArray", &[screenshot_array])
            })
        },
        screenshots_arrays,
    ])
}
