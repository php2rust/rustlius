//! `InMemoryThemeRepository`.
//!
//! Upstream: sylius/theme-bundle/src/Repository/InMemoryThemeRepository.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ThemeBundle\Repository\InMemoryThemeRepository";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ThemeBundle\Repository\ThemeRepositoryInterface"])
        .import(&[
            r"Sylius\Bundle\ThemeBundle\Loader\ThemeLoaderInterface",
            r"Sylius\Bundle\ThemeBundle\Model\ThemeInterface",
        ])
        .property("private array $themes = []")
        .property("private ThemeLoaderInterface $themeLoader")
        .property("private bool $themesLoaded = false")
        .setter(
            "__construct(ThemeLoaderInterface $themeLoader)",
            "themeLoader",
        )
        .method("findAll(): array", find_all)
        .method(
            "findOneByName(string $name): ?ThemeInterface",
            find_one_by_name,
        )
        .method(
            "findOneByTitle(string $title): ?ThemeInterface",
            find_one_by_title,
        )
        .method("private loadThemesIfNeeded(): void", load_themes_if_needed)
        .register();
}

/// `findAll()`.
fn find_all(this: &Value, _: &[Value]) -> Outcome {
    this.call("loadThemesIfNeeded", &[])?;
    this.get("themes")
}

/// `findOneByName()`.
fn find_one_by_name(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    this.call("loadThemesIfNeeded", &[])?;
    Ok(match this.get("themes")?.item(name)? {
        Value::Null => Value::Null,
        value => value,
    })
}

/// `findOneByTitle()`.
fn find_one_by_title(this: &Value, args: &[Value]) -> Outcome {
    let title = &args[0];
    this.call("loadThemesIfNeeded", &[])?;
    for (_, theme) in this.get("themes")?.pairs()? {
        if same(&theme.call("getTitle", &[])?, title) {
            return Ok(theme);
        }
    }
    Ok(Value::Null)
}

/// `loadThemesIfNeeded()`.
fn load_themes_if_needed(this: &Value, _: &[Value]) -> Outcome {
    if this.get("themesLoaded")?.is_truthy() {
        return Ok(Value::Null);
    }
    let themes = this.get("themeLoader")?.call("load", &[])?;
    for (_, theme) in themes.pairs()? {
        this.assign_item(
            "themes",
            &[Some(theme.call("getName", &[])?)],
            theme.clone(),
        )?;
    }
    this.set("themesLoaded", Value::from(true))?;
    Ok(Value::Null)
}
