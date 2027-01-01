//! `Theme`.
//!
//! Upstream: sylius/theme-bundle/src/Model/Theme.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ThemeBundle\Model\Theme";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\ThemeBundle\Model\ThemeInterface",
            "Stringable",
        ])
        .property("protected string $name")
        .property("protected string $path")
        .property("protected $title")
        .property("protected $description")
        .property("protected $authors = []")
        .property("protected $parents = []")
        .property("protected $screenshots = []")
        .method("__construct(string $name, string $path)", constructor)
        .method("__toString(): string", to_string)
        .getter("getName(): string", "name")
        .getter("getPath(): string", "path")
        .getter("getTitle(): ?string", "title")
        .setter("setTitle(?string $title): void", "title")
        .getter("getDescription(): ?string", "description")
        .setter("setDescription(?string $description): void", "description")
        .getter("getAuthors(): array", "authors")
        .method("addAuthor(ThemeAuthor $author): void", add_author)
        .method("removeAuthor(ThemeAuthor $author): void", remove_author)
        .getter("getParents(): array", "parents")
        .method("addParent(ThemeInterface $theme): void", add_parent)
        .method("removeParent(ThemeInterface $theme): void", remove_parent)
        .getter("getScreenshots(): array", "screenshots")
        .method(
            "addScreenshot(ThemeScreenshot $screenshot): void",
            add_screenshot,
        )
        .method(
            "removeScreenshot(ThemeScreenshot $screenshot): void",
            remove_screenshot,
        )
        .method(
            "private assertNameIsValid(string $name): void",
            assert_name_is_valid,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let path = &args[1];
    this.call("assertNameIsValid", &[name])?;
    this.set("name", name.clone())?;
    this.set("path", path.clone())?;
    Ok(Value::Null)
}

/// `__toString()`.
fn to_string(this: &Value, _: &[Value]) -> Outcome {
    Ok(match this.get("title")? {
        Value::Null => this.get("name")?,
        value => value,
    })
}

/// `addAuthor()`.
fn add_author(this: &Value, args: &[Value]) -> Outcome {
    let author = &args[0];
    this.assign_item("authors", &[None], author.clone())?;
    Ok(Value::Null)
}

/// `removeAuthor()`.
fn remove_author(this: &Value, args: &[Value]) -> Outcome {
    let author = &args[0];
    this.set(
        "authors",
        php::array_filter(&[&this.get("authors")?, &{
            let author = author.clone();
            php::closure(move |args| {
                let current_author = &args[0];
                Ok(Value::from(!same(current_author, &author)))
            })
        }])?,
    )?;
    Ok(Value::Null)
}

/// `addParent()`.
fn add_parent(this: &Value, args: &[Value]) -> Outcome {
    let theme = &args[0];
    this.assign_item("parents", &[None], theme.clone())?;
    Ok(Value::Null)
}

/// `removeParent()`.
fn remove_parent(this: &Value, args: &[Value]) -> Outcome {
    let theme = &args[0];
    this.set(
        "parents",
        php::array_filter(&[&this.get("parents")?, &{
            let theme = theme.clone();
            php::closure(move |args| {
                let current_theme = &args[0];
                Ok(Value::from(!same(current_theme, &theme)))
            })
        }])?,
    )?;
    Ok(Value::Null)
}

/// `addScreenshot()`.
fn add_screenshot(this: &Value, args: &[Value]) -> Outcome {
    let screenshot = &args[0];
    this.assign_item("screenshots", &[None], screenshot.clone())?;
    Ok(Value::Null)
}

/// `removeScreenshot()`.
fn remove_screenshot(this: &Value, args: &[Value]) -> Outcome {
    let screenshot = &args[0];
    this.set(
        "screenshots",
        php::array_filter(&[&this.get("screenshots")?, &{
            let screenshot = screenshot.clone();
            php::closure(move |args| {
                let current_screenshot = &args[0];
                Ok(Value::from(!same(current_screenshot, &screenshot)))
            })
        }])?,
    )?;
    Ok(Value::Null)
}

/// `assertNameIsValid()`.
fn assert_name_is_valid(_: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let pattern = r"/^[a-zA-Z0-9\-]+\/[a-zA-Z0-9\-]+$/".into();
    if false == php::preg_match(&[&pattern, name])?.is_truthy() {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from("Given name \"%s\" does not match regular expression \"%s\"."),
                name,
                &pattern,
            ])?],
        )?);
    }
    Ok(Value::Null)
}
