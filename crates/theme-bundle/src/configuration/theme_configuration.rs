//! `ThemeConfiguration`: what the `composer.json` of a theme can tell.
//!
//! Upstream: sylius/theme-bundle src/Configuration/ThemeConfiguration.php

use php_class::Class;
use php2rs_compatibility_tools::value::{Value, php_array};
use symfony_config::Error;
use symfony_config::definition::builder::TreeBuilder;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ThemeBundle\Configuration\ThemeConfiguration";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Component\Config\Definition\ConfigurationInterface"])
        .register();
}

/// `getConfigTreeBuilder()`.
pub(super) fn tree() -> Result<TreeBuilder, Error> {
    let tree = TreeBuilder::new("sylius_theme")?;
    let root = tree.get_root_node().ignore_extra_keys(true).children();
    root.scalar_node("name")?.is_required()?.cannot_be_empty()?;
    for name in ["title", "description", "path"] {
        root.scalar_node(name)?.cannot_be_empty()?;
    }
    root.array_node("parents", None)?
        .requires_at_least_one_element()
        .perform_no_deep_merging()
        .scalar_prototype()?
        .cannot_be_empty()?;
    let screenshot = root
        .array_node("screenshots", None)?
        .requires_at_least_one_element()
        .perform_no_deep_merging()
        .array_prototype()?;
    screenshot
        .validate()
        .if_true_with(|screenshot| {
            *screenshot == php_array![].into() || *screenshot == php_array!["path" => ""].into()
        })
        .then_invalid("Screenshot cannot be empty!");
    screenshot
        .before_normalization()
        .if_string()
        .then(|path| Ok(php_array!["path" => path].into()));
    let screenshot = screenshot.children();
    screenshot.scalar_node("path")?.is_required()?;
    screenshot.scalar_node("title")?.cannot_be_empty()?;
    screenshot.scalar_node("description")?.cannot_be_empty()?;
    let author = root
        .array_node("authors", None)?
        .requires_at_least_one_element()
        .perform_no_deep_merging()
        .array_prototype()?;
    author
        .validate()
        .if_true_with(|author| *author == Value::from(php_array![]))
        .then_invalid("Author cannot be empty!");
    let author = author.children();
    for name in ["name", "email", "homepage", "role"] {
        author.scalar_node(name)?.cannot_be_empty()?;
    }
    Ok(tree)
}
